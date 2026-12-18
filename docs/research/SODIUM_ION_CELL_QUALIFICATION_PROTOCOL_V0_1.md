# Sodium-ion cell qualification and run-accounting protocol v0.1

**Status:** research data contract and software reference; not a laboratory test instruction, safety procedure, BMS, electrochemical model or qualification certificate.

## 1. Purpose and claim boundary

This work admits source-bound sodium-ion cell measurement runs and computes reproducible cell-terminal charge/discharge throughput. It is the first evidence layer for later degradation, charge-acceptance and state-estimation work. It does **not** establish that the measured values are electrochemically true, that an issuer is trustworthy, that a cell is safe, or that a product meets a warranty or standards requirement.

The paradigm shift is to qualify a **condition-dependent evidence envelope**, not a chemistry label or a single nominal Wh/kg / cycle-life number.

## 2. Sodium-ion chemistry is not one benchmark class

Keep cathode and anode identities explicit. The initial family dimensions are:

| Cathode family | Typical anode grouping for this registry | Required separate treatment |
|---|---|---|
| Layered oxide | Hard carbon | High/low-SOC ageing, cathode/anode active-material loss, sodium plating evidence |
| Prussian-blue analogue | Hard carbon or other declared anode | Framework/transition-metal degradation and electrolyte/product-specific evidence |
| Polyanionic | Hard carbon or other declared anode | Distinct voltage profile, transport and energy-density envelope |
| Other / unknown | Explicitly described | No family-level extrapolation until classified |

A model fitted to one layered-oxide / hard-carbon commercial product is not a sodium-ion universal model.

## 3. Run manifest v0.1

Each run binds:
- exact cell ID, product/lot when known, form factor, cathode and anode family, nominal capacity and nominal voltage;
- original data source ID, source record ID and SHA-256 of the raw source bytes;
- run type and protocol ID/revision;
- absolute run window, elapsed monotonic sample times, explicit maximum sample gap and piecewise-linear interpolation declaration;
- raw signed current and explicit positive-current direction;
- phase segments that cover every adjacent sample interval exactly once (charge, discharge or rest);
- voltage/current/temperature calibration identities and digests whose validity covers the entire run;
- time-alignment evidence identity/digest and a declaration that the stated timing uncertainty has already been applied to the sample timebase;
- optional same-cell reference-run ID, report digest and capacity, required before a retention ratio is emitted; the report preserves all three reference fields.

Unknown units, sign conventions, interpolation semantics, calibration validity, timing evidence or source identity block evaluation. The evaluator rejects gaps above the declared maximum; it never fills, interpolates missing samples or extrapolates beyond exact run boundaries.

## 4. Numerical semantics

Raw channels are integer:
- cell voltage: mV;
- cell current: signed mA;
- cell temperature: m°C;
- elapsed time: ms.

The integrator assumes piecewise-linear voltage and current trajectories between adjacent samples, then integrates their quadratic product exactly. It does not trapezoid the endpoint power values. Charge and discharge phases are integrated separately. Rest segments are validated against a declared current threshold and excluded from charge/discharge throughput. Current polarity must match the phase declaration; a phase boundary with opposite sign must be represented by an explicit zero-current boundary sample.

Capacity is reported in µAh and energy in µWh. For adjacent samples (i) and (i+1), duration (\Delta t) in ms:

\[
\Delta Q_{\mu Ah}=\frac{(|I_i|+|I_{i+1}|)\Delta t}{7200}
\]

\[
\Delta E_{\mu Wh}=\frac{(2V_i|I_i|+V_i|I_{i+1}|+V_{i+1}|I_i|+2V_{i+1}|I_{i+1}|)\Delta t}{21{,}600{,}000}
\]

with (V) in mV and (I) in mA. Numerators are accumulated with checked u128 arithmetic; integer results are floored and the division remainders are returned so rounding is visible. This is terminal electrical throughput, not electrochemically stored energy.

Coulombic efficiency and energy efficiency are emitted only when both charge and discharge denominators are available. They are ratios, not hard-coded to be at or below 100%; ratios above unity require review rather than silent clipping. Capacity retention is emitted only against an explicit same-cell reference run and reference report digest.

## 5. Data and model benchmark stack

### Primary ageing reproduction

Bahrke et al., *EES Batteries* 2(4), 1157–1175 (2026), DOI [10.1039/D6EB00020G](https://doi.org/10.1039/D6EB00020G), reports initial characterization of 94 commercial layered-oxide / hard-carbon cells and ageing of 70 cells for almost two years or up to 5,000 EFC. The study identifies sodium plating as a relevant anode failure mechanism and reports condition-dependent degradation-mode findings: cathode active-material loss is more dominant under high-SOC operation/storage, while anode active-material loss becomes more pronounced at low SOC. The authors call for broader multi-temperature degradation work.

Companion data: [TUM repository DOI 10.14459/2026mp1840745](https://doi.org/10.14459/2026mp1840745). The repo records this as metadata-only until the actual archive, licence/terms, byte count, file inventory and per-file SHA-256 are verified.

Reproduce the authors' exact subsets, check-up definitions, cycle/EFC accounting and degradation-mode outputs before fitting a challenger. Do not infer unreported results from the abstract.

### Method comparator

Rehm et al., [“Aging of commercial sodium-ion batteries with layered oxides: how to measure and analyze it?”](https://doi.org/10.1039/D5EB00221D), *EES Batteries* 2, 665–682 (2026), provides a three-electrode ageing-method comparator. Keep this method paper distinct from the TUM 2026 ageing dataset.

### Physics-based baseline

[PyBaMM sodium-ion BasicDFN](https://docs.pybamm.org/en/v25.10.2/source/examples/notebooks/models/sodium-ion.html) is an existing DFN baseline with parameters based on Chayambuka et al. 2022. PyBaMM states that the model structure is the standard DFN with sodium-specific parameter values, and its example uses values/interpolants from a COMSOL implementation. We should parameterize and validate it against admitted sodium-ion measurements—not claim a new DFN implementation or assume it captures sodium plating/ageing without appropriate validated submodels.

### Additional datasets

The registry records the commercial sodium-ion Ragone characterization dataset (DOI 10.17632/j44rvwcpff.2) and the Hakadi 20 Ah ageing dataset as metadata-only until licence, raw snapshot, instrument, sign, unit and test semantics are verified.

## 6. Benchmark splits and reporting

Never split randomly by row. Use:
- whole-cell held-out splits;
- whole-lot/product held-out splits where lot identity exists;
- chronological forward tests;
- test-protocol-held-out tests;
- temperature-held-out tests;
- chemistry-family transfer only when the target family has independent data.

Report by cell/product/lot and condition:
- capacity and energy throughput error (MAE, RMSE, P95);
- pulse/HPPC power and impedance error when the source contains appropriate measurements;
- capacity and power retention error over time/EFC;
- nominal 90% prediction-interval coverage and width, worst-group coverage, and abstention rate;
- sodium-plating, cathode/anode active-material-loss and other mechanism classifications only where the source actually contains suitable reference analysis;
- data completeness, uncertainty, sample counts, censoring and monitoring coverage.

Separate four evidence lanes: generated/synthetic, research-published, independent laboratory-measured and operator/field-measured. Never combine them into a single accuracy score.

## 7. Proposed gates (not achieved results)

1. 100% of calculated reports link to the exact source digest, calibration evidence, clock evidence, protocol and evaluator version.
2. Zero accepted malformed source/unit/polarity/time/phase/calibration cases in frozen adversarial fixtures.
3. Exact known-answer integer accounting; phase-boundary and interval-subdivision metamorphic invariance.
4. Zero data leakage across cell/lot/time splits.
5. Nominal 90% prediction intervals target 87–93% empirical coverage on held-out measured data, while reporting sharpness and worst-group coverage; revise only after sample-size and dependence analysis.
6. Reproduce published TUM 2026 metrics on the exact source-admitted subset before any improvement claim.
7. Any economic comparison uses delivered AC MWh at a declared system boundary, matched PCS/auxiliary loads, replacement/augmentation, availability and temperature—not nominal cell price alone.

## 8. Industry comparison and differentiation

- **CATL and other manufacturers:** provide product cells, BMS/PCS integration and increasingly grid-scale sodium storage. Treat public manufacturer cycle-life, RTE, density and project announcements as manufacturer claims until independently reproduced under a common protocol.
- **PyBaMM / electrochemical modelling:** provide a strong open physics-based sodium DFN starting point. Our role is data admission, parameter provenance, matched validation and measured-vs-model error—not cloning the DFN.
- **TUM / academic ageing research:** supplies an unusually useful commercial-cell ageing reference with degradation-mode analysis. Our first goal is faithful reproduction and a better traceable evaluation protocol, not to claim better electrochemistry.
- **Incumbent BMS / EMS:** own control and product-specific limits. This work produces evidence-bound cell profiles and audit outputs for existing charge-curve, event-warning and energy-system evaluators; it must not create a second controller or schedule verifier.

## 9. Immediate next steps

1. Acquire and hash the TUM 2026 archive; record terms, snapshot date, byte count and every file digest.
2. Build a source-preserving importer from the archive's actual file formats after inspection; never infer the CSV schema from a paper abstract.
3. Reproduce initial characterization and check-up tables with exact cell IDs and protocol groupings.
4. Reproduce published degradation-mode results before attempting parameter estimation.
5. Fit a simple empirical baseline and PyBaMM sodium DFN in disjoint cell/time splits.
6. Add temperature-dependent and chemistry-family expansion only when independent data supports it.
7. Feed validated SOC/temperature acceptance profiles to the existing #2116/#8189 evaluator, and interval-censored fault evidence to #7871/#7874. No duplicate charge scheduler or alarm evaluator.

## Safety and legal boundary

No laboratory procedures, abuse-test instructions, manufacturing recipes, safety certification, operational BMS authority, or product approval are provided. Physical tests and safety work must be planned and carried out by qualified laboratories under applicable standards and site controls.
