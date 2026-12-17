# Correlation-aware tolerance-decision benchmark v0.1

## Objective

Determine whether explicit uncertainty and inter-stage correlation handling can reduce unnecessary indeterminate outcomes without admitting nonconforming interfaces.

## Algorithmic comparison arms

- **B0 Nominal-only:** compares absolute measured deviation directly with the tolerance and ignores uncertainty. This is a deliberately weak negative-control baseline.
- **B1 Unsubstantiated RSS:** assumes inter-stage independence without a correlation evidence reference. This is an intentionally inadmissible baseline; the SRIE reference must reject the missing evidence.
- **B2 Unknown-correlation upper bound:** uses sum(u_i), the Cauchy-Schwarz upper bound on the standard deviation of a sum for any valid correlation matrix.
- **C1 Declared-correlation model:** uses sqrt(u-transpose * R * u) only when R is symmetric, unit-diagonal, bounded and positive semidefinite, and the input includes an evidence reference and model revision.

B1 is not accepted as a valid production mode. It is included to demonstrate the risk of assuming independence.

## Current synthetic known-answer suite

Four cases:
1. Unknown inter-stage correlation -> upper-bound aggregation -> INDETERMINATE.
2. Evidence-referenced identity correlation matrix -> RSS aggregation -> CONFIRMED_CONFORMING under the synthetic interval profile.
3. Evidence-referenced perfect positive correlation -> upper-bound-equivalent aggregation -> INDETERMINATE.
4. Deviation clearly outside the tolerance interval -> CONFIRMED_NONCONFORMING.

A fifth negative control removes the correlation evidence reference from the identity matrix; it must return INVALID rather than treating independence as established.

A seeded 50,000-draw Gaussian cross-check compares analytic standard uncertainties to independently sampled standard deviations for identity and partial-correlation matrices. The allowed relative difference is 2% for this smoke test. It checks the linear covariance arithmetic under the assumed synthetic Gaussian models; it does not validate instrument calibration, uncertainty coverage, a non-Gaussian model or field performance.

## Primary metrics

- False conformity: a nonconforming truth labeled confirmed conforming.
- False nonconformity: conforming truth labeled confirmed nonconforming.
- Indeterminate fraction, stratified by interface type, stage and evidence quality.
- Correlation-model invalidation rate and unsupported-assumption detection.
- Mean/median expanded uncertainty and tolerance utilization.
- Decision stability under perturbation of covariance and correlations.
- Sensitivity to common-mode drift, calibration age, temperature, fixture compliance and installation sequence.
- Decision latency and operator review burden.
- Fraction of decisions with full measurement-model, calibration, correlation and configuration lineage.

## Proposed software acceptance gates

- 100% agreement with an independently implemented scalar interval oracle on the frozen challenge corpus.
- 0 invalid / non-PSD correlation matrices accepted.
- 0 unknown-correlation cases silently treated as independent.
- 0 missing-correlation-evidence cases admitted as declared correlation.
- 0 non-finite inputs or arithmetic outputs serialized as valid decisions.
- Input ordering does not change a decision when stage labels and matrix ordering are unchanged.
- Increasing an expansion factor cannot convert a nonconforming/indeterminate result into a more permissive conformity result.

These are software contract targets, not observed physical failure rates.

## Proposed physical validation target

After an approved metrology procedure and calibration chain exist:
- use matched cassette interfaces and independently determined reference truth;
- include at least 300 independent nonconforming episodes across prespecified root-cause families if a one-sided 95% upper bound near 1% on false-conformity probability is desired and no false conformities are observed;
- do not count multiple scans of one article as independent episodes;
- separately report false rejection and indeterminate outcomes;
- freeze the uncertainty model, correlation evidence, tolerance limits and holdout before evaluation;
- include common-mode and correlated errors, not only independent sensor noise.

The 0/300 statement is a prospective statistical design target, not a result. The exact confidence procedure and independence assumptions must be preregistered.

## Commercial/industry comparison

Do not compare this reference algorithm to a broad BIM product by feature count. Match:
- exact cassette and interface configuration;
- sensor, calibration and measurement procedure;
- tolerance source and decision rule;
- evidence completeness and age;
- baseline workflow and operator intervention;
- physical acceptance referee.

Commercial BIM/MEP coordination, dimensional metrology and digital-twin platforms may already implement sophisticated tolerance and measurement workflows. The opportunity is to compose source-bound measurement evidence, explicit uncertainty/correlation assumptions and lifecycle acceptance across design, manufacturing, installation, repair and recommissioning.

No SOTA or commercial superiority claim is supported by the synthetic benchmark.