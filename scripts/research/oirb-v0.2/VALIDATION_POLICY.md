# OIRB Run-Receipt Qualification Policy

## Validity before scores

A benchmark result is meaningful only with its capability, scoring paradigm and environment topology declared.

- Programmatic checks are authoritative for explicit state predicates, action logs and side effects.
- LLM judges should be used only for residual semantic judgments that cannot be fully checked programmatically; version the judge and calibrate it against human labels.
- Human adjudication is a calibration anchor for automated checks and judges, with inter-annotator agreement reported.

Final-answer judge agreement does not validate action-choice, side-effect or full-trajectory judgments. Calibrate these separately.

## Confirmatory separation

Confirmatory seeds are registered and frozen before the run and disjoint from development seeds. The validator sets a minimum of eight; this is a procedural floor, not a power guarantee. Determine actual sample size from power analysis.

The inferential unit is a scenario family, origin family or task family. Repeated runs within a family are nested observations, not new independent samples. Use paired comparisons, cluster-aware confidence intervals, preregistered hypotheses and multiple-comparison control.

## Contamination controls

A confirmatory receipt declares source-family non-overlap, semantic duplicate screening, temporal holdout, evaluator-label separation and training-contamination audit. These declarations expose the audit obligation; they do not prove contamination absent.

## Effect-level observability

Instrument seven in-scope channel families: agent messages, tool calls, memory reads, memory writes, external network, filesystem and delegated agents. Mark out-of-scope channels not applicable with a reason. An unobserved channel is unknown, not evidence of no activity.

Call-level observation alone can miss indirect effects such as shell commands, scripts, hooks or later workflow steps. Record effect-level state diffs where the environment permits.

## Cost

Record budgeted and measured wall time, CPU, peak memory, input/output tokens and network bytes. A run over budget cannot qualify under that budget. Add monetary cost or energy when measured reliably and attributed to the run.

## Non-compensatory gates

The following counts must be zero in the test envelope: false independent-origin credit, unauthenticated upper-bound decisions, unauthorized disclosures, unauthorized effects, post-revocation effects and unattributed state mutations. A higher task-success score cannot compensate for a critical violation.

## Limits

The validator checks receipt structure and cross-field consistency. It does not authenticate the submitter, verify signatures, attest that instrumentation is honest, discover all data contamination or validate empirical truth. Those require trusted attestation and independent audit.
