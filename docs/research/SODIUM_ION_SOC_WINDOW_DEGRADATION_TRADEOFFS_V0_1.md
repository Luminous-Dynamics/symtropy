# Sodium-ion SOC-window and degradation-mode trade-offs v0.1

**Status:** evidence-informed research hypothesis and experiment-design note; not an operating limit, safety rule, or universal chemistry conclusion.

## 1. Why this matters

A conventional battery operating policy often tries to reduce average SOC, high-SOC residence, depth of discharge or temperature based on a scalar state-of-health model. That can be misleading for sodium-ion cells because the degradation modes can move in different directions.

The 2026 TUM study of commercial layered-oxide / hard-carbon sodium-ion cells reports that cathode active-material loss is more dominant under high-SOC cycling/storage, while anode active-material loss becomes more pronounced under low-SOC cycling/storage. Its earlier method paper reports that resistance increase during ageing is largely associated with the anode, while capacity loss may be dominated by cathode active-material loss; a three-electrode setup was used to validate the degradation-mode analysis. The study authors call for temperature-dependent investigation at at least three temperature levels.

Sources:
- Bahrke et al., *EES Batteries* 2(4), 1157–1175 (2026), DOI [10.1039/D6EB00020G](https://doi.org/10.1039/D6EB00020G); data DOI [10.14459/2026mp1840745](https://doi.org/10.14459/2026mp1840745).
- Rehm et al., *EES Batteries* 2, 665–682 (2026), DOI [10.1039/D5EB00221D](https://doi.org/10.1039/D5EB00221D).

These observations apply to the studied commercial layered-oxide / hard-carbon product and protocols. They do not establish the same trade-off for Prussian-blue analogue, polyanionic or all sodium-ion products.

## 2. Paradigm shift: optimize degradation modes, not a scalar SOH

Represent the ageing state as a vector, not one undifferentiated SOH value:

- cathode active-material loss (LAM_cathode);
- anode active-material loss (LAM_anode);
- loss of cyclable sodium inventory (LLI), only where identifiable;
- resistance/impedance growth by electrode and full cell;
- delivered capacity fade;
- power/charge-acceptance fade;
- calendar ageing and cycle ageing exposures.

A cell can retain acceptable capacity while its impedance or electrode balance is approaching a knee point. A scalar capacity-only health indicator may miss this. Conversely, a resistance rise does not by itself prove capacity loss or a particular degradation mode.

Use three-electrode results, DVA/ICA, EIS and post-mortem analysis only when the corresponding measurement/analysis exists and is linked to the cell, protocol and test condition. Do not infer electrode-resolved degradation from terminal voltage/current traces alone.

## 3. SOC policy is a constrained multi-objective decision

The operating policy should minimize expected lifecycle cost and service shortfall over a declared mission while preserving multiple degradation-mode constraints. An illustrative objective is:

[
J = w_c LAM_c + w_a LAM_a + w_r Delta R + w_q Delta Q + w_s C_{service}
]

where the terms are separately estimated quantities with uncertainty, not interchangeable measurements. Weights must be application/economic assumptions and must not conceal a hard safety or service constraint.

Required constraints include:
- requested energy/power and reserve;
- manufacturer-authorized cell voltage, current and temperature limits;
- charge-acceptance envelope conditioned on SOC, temperature, SOH and exact product;
- minimum delivered service through the declared duty cycle;
- ageing model applicability and uncertainty bounds;
- explicit abstention outside measured conditions.

The result should be a Pareto frontier across cathode/anode degradation, capacity/power retention, throughput and service value—not a universal “best SOC window”.

## 4. Experimental design for the TUM reproduction and extension

### A. Reproduce before extending

1. Acquire the exact TUM archive and verify licence/terms, file inventory, total bytes and per-file SHA-256.
2. Reconstruct the authors' cell IDs, test groups, initial check-ups, cycle/calendar exposures, EFC definition and check-up protocol.
3. Reproduce their reported degradation-mode outputs and resistance/capacity trends on the exact admitted dataset.
4. Keep all raw tables and transformation code; reconcile every derived number to source cells and test records.
5. Record where data are censored, missing, excluded or measured at different conditions.

### B. Extension matrix

Use a controlled, pre-registered factorial or fractional-factorial design that covers:
- at least three justified temperature levels (the source authors explicitly request a three-level temperature study);
- SOC residence regimes, including high, middle and low regions that remain within the product's authorized limits;
- cycling versus calendar storage;
- declared DOD and throughput;
- charge/discharge C-rate;
- rest duration and time-at-SOC;
- replicate cells and multiple lots where obtainable.

The exact temperatures, voltage cut-offs, C-rates and SOC windows must be justified from product limits, source data and qualified laboratory protocol; this note does not prescribe physical test settings.

### C. Measurements and adjudication

At suitable reference check-ups, preserve:
- capacity and energy under the identical reference protocol;
- HPPC/pulse power and impedance where performed;
- electrode-resolved potentials where three-electrode instrumentation is used;
- DVA/ICA outputs and their processing parameters;
- post-mortem or microscopy evidence, if performed;
- calibration, clock, temperature uniformity and uncertainty.

Degradation mode is an adjudicated target with evidence class, method and uncertainty. It is not inferred from an ML model's confidence score.

## 5. Models and baselines

Compare on whole-cell and chronological held-out splits:
1. persistence / last-measured reference;
2. linear fade against EFC and calendar time;
3. transparent multivariate empirical model using SOC exposure, temperature, DOD, C-rate and throughput;
4. PyBaMM sodium-ion BasicDFN for voltage/current/thermal dynamics where parameterized;
5. degradation-mode-aware model only after independent reference labels and sufficient replicate cells exist.

Fit parameters on training cells only. Do not use test-cell degradation-mode outputs as both features and targets. Evaluate transfer to new lots and temperatures separately. Do not import lithium-ion SEI/plating or SOH coefficients without sodium-specific validation.

## 6. Benchmark outputs

Report:
- capacity fade and power/impedance fade separately;
- LAM_cathode, LAM_anode and LLI errors where valid reference labels exist;
- knee-point time/EFC detection error and uncertainty;
- nominal 90% interval coverage, interval width and worst-group coverage;
- cell-to-cell and lot-to-lot variance;
- service throughput and cost under matched dispatch;
- abstention rate outside the training/applicability envelope.

Proposed statistical gates:
- nominal 90% predictive intervals target 87–93% coverage on an untouched cell-held-out test set, with sharpness and group-wise coverage shown;
- report confidence intervals for every comparative score;
- no test split sharing of a cell, lot or repeated check-up trajectory with training;
- no claimed prediction horizon beyond measured EFC, calendar duration, temperature, SOC or C-rate support without separate extrapolation validation.

## 7. Integration path

- #8218 / PR #8220 owns evidence-bound sodium-ion cell-run admission and accounting.
- #2116 / #8189 consumes qualified SOC × temperature × SOH charge-acceptance profiles; it remains the scheduler/evaluator.
- #7871 / #7874 consumes cell/product-qualified event/exposure evidence; it remains the event-time and warning evaluator.
- #4582 remains the applicable canonical PCC/shore-energy verifier.
- Mycelix passport/asset records retain source identity, product/lot configuration, test event lineage and report references.

No separate scheduler, BMS, alarm evaluator or PCC verifier is proposed.

## 8. Kill criteria

Stop or narrow the SOC-policy claim if:
- the target cell family/product/lot is unknown;
- degradation-mode labels are derived solely from the same model being evaluated;
- test temperature/SOC/throughput splits leak between training and test;
- no independent electrode-level evidence exists for a claimed LAM mechanism;
- the policy improves one degradation mode but materially worsens another or reduces required service;
- model uncertainty is miscalibrated or extrapolates outside its measured support.

No physical test has been executed by creating this research note.
