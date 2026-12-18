# Living Garden Compiler — Measurement Observability Contract v0.1

Status: research proposal. The contract defines what field measurements can support; it does not prescribe universal sensor counts.

## 1. Paradigm shift: observability before instrumentation

Do not begin by asking which sensors are available or how many can be installed. Begin with a claim or decision, then identify the physical measurements needed to support it.

```text
decision / claim
    -> target variable and required spatial granularity
    -> candidate measurement methods
    -> sensor or manual observation layout
    -> calibration and uncertainty
    -> observability / coverage assessment
    -> supported inference or explicit abstention
    -> intervention and independent outcome
```

A single garden-wide water meter may support a whole-garden irrigation total. It does not support a claim that one specific bed used less water than another. A rain gauge supports rainfall at its location; it does not prove identical rain input under a roof overhang or adjacent canopy. A soil-moisture sensor is a local sample, not a full root-zone map.

When the layout cannot distinguish the target plots, report at the coarser supported level. Do not compensate for inadequate physical observability with model confidence.

## 2. Measurement classes

For every observation distinguish:
- measured: value, unit, time, method, position, instrument/observer and provenance exist;
- not measured: no observation was attempted;
- missing: an expected observation was not captured;
- below detection: the method's limit is known but the signal is below it;
- unsupported granularity: a measurement exists but cannot support the requested spatial or temporal attribution;
- model estimate: output derived from explicit inputs and a versioned model;
- hypothesis: proposed explanation without qualifying measurement.

These states must not collapse into zero.

## 3. Claim-to-measurement matrix

| Claim / decision | Minimum defensible evidence | Common under-observation failure | Supported level if sparse |
|---|---|---|---|
| Rainfall contribution | Calibrated gauge, timestamp, siting metadata | Weather app cell or sheltered gauge used as exact plot rainfall | Site/garden estimate, not bed-specific |
| Per-bed irrigation | Calibrated per-plot volume or calibrated emitter flow × runtime | One shared inlet meter for multiple plots | Shared irrigation zone only |
| Tank storage autonomy | Opening/closing volume using tank geometry/calibration; inflow/outflow if needed | Level sensor without tank shape/dead-volume curve | Approximate storage band |
| Crop water stress | Repeated soil-moisture measurements at fixed depth/position, crop stage and method; plant observations | One sensor used as if it represents all beds and root zones | Sensor point/zone only |
| ETc-based planning | Documented ETo, crop/stage Kc, effective rainfall and root-zone assumptions | Generic Kc or distant weather data without uncertainty | Planning envelope, not irrigation instruction |
| Microclimate benefit | Paired reference and garden sensors with matched siting/time and seasonal context | Single temperature sensor without control point | Local point difference only |
| Pollinator habitat value | Repeated standardized observation windows and flowering-area context | Opportunistic observations with variable effort/weather | Local visitation index |
| Soil improvement | Repeat sampling at fixed locations/depth/method, competent lab | Different sampling depth or method between years | No defensible temporal trend |
| Household economic benefit | Actual input costs and household purchases displaced, comparable period | Retail crop prices multiplied by theoretical yield | Gross replacement-value estimate only |

## 4. First pilot measurement architecture

For the 16-plot mulch × irrigation factorial:

### Required
- One site rainfall gauge in an open, representative position; log each event or daily total.
- Plot-resolved irrigation volume. For manual watering use a calibrated graduated vessel per plot. For drip, measure emitter discharge and runtime for each plot or an equivalently validated plot-resolved method.
- A shared weather/ETo source with station identity and distance or a locally measured weather station if ETc planning is part of the trial.
- A portable, calibrated soil-moisture probe applied at predeclared depth/positions in every plot at the same measurement times, or a justified sampling design that limits inference accordingly.
- A calibrated scale for edible harvest and discarded mass.
- A timestamped labour log by plot and task.

### Optional, decision-dependent
- Tank level gauge with a validated level-volume curve.
- Flow meter on roof capture or tank outlets.
- Continuous air/soil temperature sensors at treatment and reference positions.
- Electrical conductivity and pH field meters, cross-checked as appropriate.
- Automated pollinator camera/recognition only if taxonomic performance and privacy are validated; manual timed observations are a simpler baseline.

No universal sensor count is specified. Select equipment using the resolution required by the experimental unit, budget, calibration burden, expected effect size and measurement uncertainty.

## 5. Calibration and uncertainty

Each quantitative observation should retain:
- quantity and SI-compatible unit;
- device make/model or manual method;
- instrument ID and calibration date;
- resolution, accuracy/uncertainty and detection limit where applicable;
- location/plot/depth/height;
- timestamp and time zone;
- operator or automated source;
- raw reading, correction/calibration transform and derived value;
- quality flags and reason for exclusion.

For two measured quantities in a derived ratio, propagate or bound uncertainty. For irrigation L/kg, the uncertainty in both delivered volume and harvested mass matters. A small apparent treatment improvement must not be claimed where instrument uncertainty is of similar magnitude.

## 6. Decision observability

Create a record for each important claim:

```text
claim_id
target_variable
required_resolution
available_measurements[]
coverage_fraction
calibration_status
uncertainty_envelope
known_blind_spots[]
supported_inference_level
abstention_reason
```

A decision that needs plot-level irrigation but has only a garden-wide meter must be marked unsupported at plot level. The system may still report the garden-wide total.

## 7. Relationship to existing Symtropy work

This contract reuses the evidence-boundary pattern from:

docs/research/civbench-jhb-water/localization_observability.v0.1.md

That benchmark separates physical observability from model localization and requires a model to abstain from unsupported spatial precision. LGC transfers the general principle to garden measurements; it does not import the water-distribution-network solver, pipe-localization task, or CivBench scoring protocol.

Recommended ownership:
- Field measurement and physical provenance: site operator / sensor owner; Sol-Atlas can retain spatial reference and measurement custody where appropriate.
- Deterministic water/resource accounting: standalone LGC core first; later Symtropy integration only after validation.
- Model estimates and scenario runs: Symtropy, explicitly labelled MODEL_ESTIMATE.
- Evidence provenance, access, and knowledge permissions: Mycelix-compatible contracts.
- Interpretation and planning: Symthaea may propose hypotheses but cannot turn missing evidence into fact.

## 8. Acceptance tests

1. A garden-wide meter cannot produce bed-level irrigation comparisons.
2. A missing rainfall reading remains missing, not zero.
3. A sensor outside the declared plot/height/depth cannot silently support a plot-specific claim.
4. Uncalibrated or out-of-range observations are flagged and excluded from primary analysis.
5. Derived resource ratios retain both numerator and denominator provenance.
6. If instrument uncertainty exceeds the registered minimum relevant effect, the outcome is reported inconclusive.
7. Model estimates remain distinguishable from observations after export, synchronization and aggregation.
8. Aggregate reports do not reveal exact private household coordinates or sensitive site details without consent.

## 9. Sources

- Symtropy, CivBench observability-qualified localization evaluation v0.1: docs/research/civbench-jhb-water/localization_observability.v0.1.md.
- FAO-56 crop evapotranspiration: https://www.fao.org/4/X0490E/x0490e00.htm.
- Acevedo-De-los-Ríos et al. (2025), urban agriculture in the Global South: https://doi.org/10.1016/j.eiar.2025.108040.
