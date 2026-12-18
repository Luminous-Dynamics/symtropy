# Sodium-ion state-of-the-art and industry comparison — December 2026

## What is actually competitive today?

IEA's 2026 commentary says sodium-ion production remained below 1% of global lithium-ion battery production in 2025, while commercial deployments were beginning to expand. It discusses reported sodium-ion cell energy densities up to roughly 175 Wh/kg versus up to roughly 205 Wh/kg for LFP, and notes a low-temperature advantage reported by manufacturers/research, but also highlights production concentration and supply-chain maturity as constraints.

This means a sodium-ion business case should not be framed as “sodium is cheaper than lithium” in isolation. Its value depends on application-specific service: cold-climate power and usable capacity; high-power operation; safety and thermal architecture proven for the actual product; cycle/calendar ageing and augmentation; installed-system cost and AC MWh delivered; and supply-chain concentration, critical-material exposure and recycling.

Do not use one density or cycle-life number as a technology-wide property.

## Commercial system claims versus independent evidence

CATL's June 2026 announcement of its TENER sodium-ion storage system describes a 30+ MWh modular system and reports system-level RTE, auxiliary-power and BMS claims. These are useful hypotheses for an independent benchmark, but they remain manufacturer-originated claims until verified against source meter boundaries, test windows, instrumentation, temperature, dispatch profile, auxiliary loads and independent cell/pack data.

A December 2026 industry report describes initial sodium-ion cell deliveries to a 100 MW / 400 MWh LFP+sodium hybrid project and cites manufacturer cycle-life/lifetime claims. Treat the deployment as evidence of commercial activity, not evidence that the quoted cycle life has been independently validated.

## Baseline comparison

| Baseline / actor | What it already does well | What we should not claim to have invented | Our testable contribution |
|---|---|---|---|
| PyBaMM sodium-ion BasicDFN | Open electrochemical DFN structure and sodium parameter set | A new DFN or generic physics solver | Source-bound parameter provenance, matched cell-level validation, explicit applicability limits and degradation-model comparison |
| TUM commercial-cell ageing research | 94-cell initial characterization, 70-cell ageing campaign, check-ups and degradation-mode analysis | Discovery of the reported degradation patterns | Faithful reproduction, richer provenance, explicit split audit and uncertainty-calibrated transfer tests |
| Cell manufacturers | Product-specific datasheets, BMS/PCS integration and production | Manufacturer replacement or new chemistry claims from synthetic data | Independent source admission, protocol comparability and measured-vs-claimed qualification |
| BMS/EMS vendors | Live telemetry, product-specific protection and dispatch | Another BMS, EMS or scheduler | Chemistry-specific evidence profiles consumed by existing charge-curve, event and energy assurance owners |
| Independent laboratory programmes | Calibration, controlled testing and physical evidence | Laboratory authority | Data contracts, cross-study reproducibility and independent evaluation tooling |

## Paradigm shifts we should pursue

1. **Chemistry label → electrode-pair and product identity.** A layered oxide / hard-carbon cell is not interchangeable with PBA / hard-carbon or polyanionic sodium-ion.
2. **Nominal Wh/kg → service envelope.** Include temperature, SOC, C-rate, cell-to-cell spread, end-of-life, auxiliaries and the full cell-to-system boundary.
3. **Scalar SOH → degradation-mode-aware state.** Keep capacity fade, power fade, impedance growth, sodium plating indicators and electrode active-material loss distinct. Use post-mortem and three-electrode evidence only where measured.
4. **One “cycle life” → exposure ledger.** Retain cumulative Ah/Wh throughput, EFC definition, DoD, mean SOC, temperature histogram, rest/idle, charge rate, cutoff policy and calendar time.
5. **Black-box accuracy → calibrated selective prediction.** Report intervals, coverage, sharpness, worst-group performance and abstention. Unknown should remain unknown.
6. **Cell benchmark → service benchmark.** Translate validated cell envelopes through module, pack, PCS and POC with independently measured conversion losses and auxiliary consumption.
7. **Periodic testing → value-of-information.** Use the existing #7875 active-diagnostic/VOI work to select the next authorized measurement only when its conservative decision value is positive. Entropy reduction alone is not a safety improvement.
8. **Central database → provenance graph.** Bind each claim to raw bytes, protocol, instrument calibration, time alignment, test environment, model version and lifecycle identity.

## Proposed benchmark ladder

| Gate | Proposed acceptance target | Evidence needed |
|---|---|---|
| Source admission | 100% of admitted runs carry raw-source digest, cell identity, protocol, calibration and timebase evidence | Real TUM archive and additional product datasets |
| Numerical accounting | Exact fixed-point known answers; zero accepted gaps, wrong signs, duplicate timestamps or expired calibration | Synthetic and metamorphic fixtures, then independent importer cross-check |
| Paper reproduction | Reproduce the TUM 2026 paper-defined subset and degradation-mode outputs within pre-registered numerical tolerances | Raw archive, exact cell/test mapping and source code/calculation definitions |
| Model calibration | Nominal 90% interval coverage target 87–93%; report width and worst group | Held-out measured cells with sufficient independent groups |
| Generalization | Whole-cell, whole-lot/product, forward-time and temperature-held-out tests | Multiple cells/lots/protocols/temperatures |
| Charge acceptance | Measured SOC × temperature × SOH charge envelope, with uncertainty and no out-of-domain extrapolation | Independent charge/discharge runs and product-specific data |
| Event warning | Definite/possible/ambiguous warning rates and false alarms per fully monitored exposure | Interval-censored event labels, verified coverage and the existing BMS event evaluator |
| System service | POC AC RTE, auxiliary fraction, unfulfilled energy, availability, degradation and cost per delivered AC MWh | Independent PCS/POC meters and matched system conditions |

These are research targets, not demonstrated performance. A 90% interval coverage target is only meaningful with enough independent cells/lots and a pre-registered split and calibration method.

## Fair comparisons

### Electrochemical model

Compare to PyBaMM BasicDFN as the physics baseline; compare a reduced-order empirical model as a lower-cost baseline. Fit parameters only on training cells, then validate on held-out cells and operating conditions. Never use degradation-mode analysis from the test cells as an input feature if it is also the target.

### Ageing model

Include last-observation / linear fade and a transparent throughput-temperature-SOC baseline. Compare more complex learned models only after those baselines. Report extrapolation beyond observed EFC as unvalidated.

### Sodium versus LFP

Use matched cell geometry/nominal energy, temperature, C-rate, SOC window, test equipment, measurement uncertainty and discharge endpoint. Then separately compare product/pack systems at equal delivered AC service and warranty reserve. Do not normalize with literature values drawn from unmatched tests.

### Commercial BESS

Reconcile PCS/AC/PCC and auxiliary meters independently. The cell-terminal evaluator cannot certify system RTE; use the existing Symtropy energy/PCC owners for their declared scope.

## Kill criteria

- Stop a chemistry-level claim if cathode/anode family, product identity or test protocol is unknown.
- Stop model fitting if dataset licence/terms, source hash or cell identity are unresolved.
- Stop cross-validation if rows from one cell or one ageing trajectory leak across train/test.
- Stop an extrapolation claim beyond measured temperature, C-rate, SOC or ageing exposure.
- Stop a system superiority claim if PCS, auxiliary loads, temperature and POC boundary are not matched.
- Stop any safety or lifecycle conclusion that is not supported by independent physical evidence.

## Open work

- #8218 is the canonical research issue for this sodium-ion cell evidence/benchmark layer.
- #2116/#8189 remains the charge-acceptance screen; #7871/#7874 remains the interval-censored warning evaluator; #4582 remains the applicable POC/shore-energy verifier.
- The data registry in this PR is metadata-only. It does not imply that any raw archive has been downloaded or admitted.
