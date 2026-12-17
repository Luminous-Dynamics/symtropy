# Correlation-aware tolerance decisions v0.1

## 1. Scope

This reference evaluates scalar translation-deviation decisions independently on X/Y/Z for a three-stage chain:

- HOST_AS_BUILT
- MODULE_FACTORY
- INSTALLATION

It consumes stage deviations and standard uncertainties. The standard uncertainties are assumed inputs; calibration, covariance validity and source evidence are not authenticated here.

## 2. Correlation-aware aggregation

For standard uncertainties u_i and inter-stage correlation matrix R:

u_c = sqrt(u-transpose * R * u)

The declared R must be symmetric, unit-diagonal, have coefficients in [-1,1], and be positive semidefinite.

Two policies are supported:

### Unknown correlation

Use:

u_c_upper = sum(u_i)

This is the Cauchy-Schwarz upper bound on the standard deviation of the sum for any valid correlation matrix. It is not a deterministic absolute-error bound and it does not itself imply a coverage probability.

### Declared correlation

Use the declared positive-semidefinite correlation matrix and retain its evidence reference and model revision in the output. The software validates only the matrix's mathematical properties and presence of references. It does not verify the provenance, correctness or applicability of the referenced evidence.

An independence matrix is not accepted without an evidence reference. A wrong but well-formed evidence reference can still be supplied; independent metrology review remains necessary.

## 3. Interval conformity decision

For measured scalar deviation d, tolerance T and expanded uncertainty U:

L = max(0, abs(d)-U), H = abs(d)+U

- CONFIRMED_CONFORMING when H <= T.
- CONFIRMED_NONCONFORMING when L > T.
- INDETERMINATE otherwise.

The decision boundary is intentionally asymmetric at equality: touching the tolerance on the lower interval boundary remains indeterminate; touching on the upper boundary is considered conforming under this declared interval rule.

The expansion_factor multiplies the combined standard uncertainty. For the synthetic profile it is a reference multiplier, not a statistical coverage factor. The implementation forbids attaching a coverage probability to this reference basis.

A separate OWNER_DECLARED_COVERAGE mode requires a declared probability, uncertainty model reference and coverage evidence reference. Those fields are not authenticated by this software. Its result remains DECISION_SUPPORT_ONLY.

## 4. Overall decision

Axes are non-compensatory:
- any confirmed nonconforming axis => overall confirmed nonconforming;
- otherwise any indeterminate axis => overall indeterminate;
- only three confirmed conforming axes => overall confirmed conforming.

No weighted score can offset a failed axis.

## 5. Limits

This v0.1 does not implement:
- uncertainty evaluation from raw calibration certificates;
- correlation estimation from repeated measurement data;
- cross-axis covariance;
- rotational covariance propagation or SE(3) adjoint transport;
- nonlinear measurement-model propagation;
- Monte Carlo propagation from non-Gaussian input distributions;
- calibration traceability, ISO conformity assessment, laboratory accreditation or instrument management;
- physical assembly, sealing, leakage, electrical, airflow, commissioning or safety qualification.

The module is a separable decision layer. It does not yet change the ACCEPT/DEFER/REJECT dispositions emitted by PR #8169. Integration must follow independent mathematical review and exact-owner agreement.

## 6. Next validation sequence

1. Independent implementation of matrix validation and scalar oracle.
2. Property-based comparison against direct quadratic-form calculations.
3. Monte Carlo coverage experiments under frozen synthetic Gaussian and non-Gaussian models.
4. Sensitivity to correlation uncertainty and model misspecification.
5. Calibration-lab study using repeated measurements and a gauge R&R / uncertainty budget.
6. Matched cassette-interface trials with false-conformity and false-rejection denominators.

Do not tune uncertainty multipliers or acceptance limits after inspecting the holdout.