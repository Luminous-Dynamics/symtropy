---
title: FIELD Experiment and Comparison Receipt Template
identifier: FIELD-EXPERIMENT-RECEIPT-001
version: 0.1
status: template-not-evidence
parent_issue: https://github.com/Luminous-Dynamics/symtropy/issues/8081
---

# FIELD-EXPERIMENT-RECEIPT-001 — Reproducibility and decision receipt

> This template is not evidence itself. A completed receipt records what was done, what was not done, and the exact basis of every claim.

## A. Record identity

- Receipt ID:
- Parent issue / work package:
- Protocol ID and revision:
- Pre-registration timestamp and immutable reference:
- Responsible organization / test owner:
- Independent reviewer:
- Status: planned / authorized / running / completed / failed / invalidated / skipped
- Claim ceiling:

## B. Product and configuration

For every control and candidate:
- Manufacturer / designer:
- Exact product name:
- SKU / article number:
- Serial / lot:
- Revision / firmware:
- Material and process batch:
- Dimensions / mass / accessories:
- Wear and maintenance history:
- Configuration digest:
- Source documents and retrieval date:

## C. Mission and environment

- Functional unit:
- User/team population and sampling frame:
- Required service/capabilities:
- Mission duration and task sequence:
- Environmental profile and transitions:
- Carried resources:
- Cached/vehicle-supported resources:
- Resupply assumptions and access constraints:
- Failure scenarios and required degraded modes:
- Explicit exclusions and why:

## D. Method and design

- Test method / standard / edition:
- Exact deviations:
- Specimen/sample identity:
- Randomization seed and allocation:
- Blocking factors:
- Independent unit / experimental unit:
- Repeated-measures structure:
- Sample-size rationale:
- Primary endpoint:
- Secondary endpoints:
- Minimum important difference:
- Non-inferiority/safety limits:
- Analysis plan and multiplicity treatment:
- Stopping rule:
- Invalid/excluded data rules:

## E. Measurement system

For each instrument or sensor:
- Instrument ID / model / range:
- Calibration certificate and validity:
- Calibration uncertainty:
- Resolution and sampling frequency:
- Mounting/orientation and coordinate frame:
- Environmental compensation:
- Measurement-system analysis:
- Data acquisition software/firmware:
- Raw file references and SHA-256:
- Clock synchronization and timestamp basis:

## F. Observation and uncertainty

For each reported metric:
- Metric name and unit:
- Sample count and experimental unit:
- Raw observation reference:
- Statistic and estimator:
- Standard uncertainty / covariance:
- Expanded uncertainty, coverage factor and coverage probability:
- Distribution/model assumption:
- Calibration/budget derivation reference:
- Missingness and exclusions:
- Trial-to-trial variation:
- Measurement uncertainty kept separate from model discrepancy and sampling uncertainty:

Do not infer joint coverage from separate marginal intervals without a joint model. Do not treat repeated observations from one specimen as independent specimens.

## G. Execution outcomes

- Successful runs:
- Failed runs:
- Aborted runs:
- Invalidated runs and reason:
- Skipped/unrun cases and reason:
- Deviations:
- Environmental excursions:
- Equipment failures:
- Safety events / near misses:
- Repairs and post-repair qualification:
- All raw records preserved: yes/no and reference

## H. Analysis and decision

- Evaluator / source commit:
- Dependency lock / toolchain:
- Hardware / OS:
- Seeds:
- Commands:
- Output files and digests:
- Feasibility gates and their evidence:
- Pareto / partial-order result:
- Confidence/uncertainty statement:
- Robustness/sensitivity results:
- Alternative explanations:
- What would change the decision:
- Decision: accept / reject / hold / incomparable / insufficient evidence
- Decision authority and record reference:

## I. Claim audit

For each proposed public claim:
- Exact wording:
- Evidence class: manufacturer declaration / synthetic / model / measured / independent test / certified / unknown
- Applicable product revision and mission envelope:
- Supporting receipt IDs:
- Unsupported extrapolations explicitly excluded:
- Reviewer:
- Approval state:

## J. Reproduction

- Clean reproduction environment:
- Exact commands:
- Data acquisition instructions:
- Data license and redistribution status:
- Reproduction result:
- Differences from original run:
- Independent reproduction reviewer:
- Final archive / manifest digest:

## Hard rules

- Unknown is not zero.
- Skipped/queued is not passed.
- Simulation is not measurement.
- Signature validity is not physical truth.
- A passing average cannot compensate for a failed mandatory safety limit.
- No physical or superiority claim without a valid system boundary, matched controls and qualified evidence.
