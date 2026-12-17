# Living Garden Compiler — Symtropy Integration Notes v0.1

## 1. Boundary

The existing Symtropy biosphere runtime is a bounded ecological simulation with habitat fields, functional guilds, population cohorts, flows, disturbance, ecological transitions and observability.

Living Garden Compiler (LGC) is a real-world design and evidence tool. It should not be fused into the runtime as an unqualified source of ecological truth.

Recommended relationship:

- LGC owns household intent, site qualification, botanical records, garden layouts, crop cohorts, field observations, resource ledgers, trial protocols and measured outcomes.
- Symtropy owns deterministic scenario simulation of ecological fields, guild interactions, resource flows, disturbance and recovery where a declared model exists.
- Symtropy can accept versioned scenario inputs and emit model estimates.
- LGC preserves model estimates as MODEL_ESTIMATE with model version, input fixture and uncertainty; only instrument/lab/observer records may create MEASURED_FIELD observations.

## 2. Mapping

| LGC concept | Symtropy analogue | Boundary |
|---|---|---|
| Garden site / zone | Ecological region / cell | LGC retains real property data and privacy policy |
| Soil, water, light, temperature | Habitat fields | Simulated fields are not site measurements |
| Plant taxon / accession | Species or population provenance | Taxonomy and nursery lot remain in botanical registry |
| Plant functional role | Functional guild | Guild abstraction must name lost detail |
| Crop cohort | Population cohort / cohort delta | Harvest records remain explicit physical observations |
| Rain/irrigation/compost | Ecological transactions | Preserve units and mass-balance residuals |
| Pest/drought/pruning | Disturbance event | Intervention provenance and authority are explicit |
| Predicted succession | Model estimate | Never represented as measured field succession |

## 3. Spatial geometry boundary

The standalone LGC geometry kernel currently evaluates oriented rectangular envelopes against a rectangular site boundary using one declared site-local metric frame. It checks boundary clearance, pairwise envelope separation, and the review state of the boundary survey and fixed-feature inventory.

Symtropy should not interpret a CLEAR result as a complete site-safety or construction approval. The adapter may pass geometry only when:
- the coordinate-frame identifier resolves to retained survey provenance and a documented transform;
- all fixed features/obstacles required by the design are inventoried;
- boundary and obstacle review gates are PASS;
- shape limitations are declared (v0.1 does not represent irregular parcel boundaries or holes).

Keep raw surveyed geometry and its evidence in LGC. A Symtropy scenario should receive a versioned geometry snapshot, not mutable live property data. Simulated geometry or ecological fields remain MODEL_ESTIMATE, never MEASURED_FIELD. A geometry conflict should be a hard feasibility constraint, not a weighted objective penalty.

## 4. Simulation opportunities

Potential Symtropy scenarios:
- simple root-zone water bucket and irrigation scheduling;
- canopy shade and microclimate envelopes;
- biomass and nutrient flow accounting;
- competing annual/perennial guilds;
- disturbance and recovery after drought/heat/frost;
- invasive introduction and containment scenarios;
- garden-network habitat connectivity at landscape scale.

These should be staged. Start with water balance, crop cohort accounting and a transparent shade envelope before simulating complex species networks.

## 5. Validation ladder

1. Dimensional checks and deterministic unit tests.
2. Analytical fixtures with known water/volume balances.
3. Historical weather replay with declared ETo and rainfall sources.
4. Comparison to independent soil-moisture and flow measurements.
5. Out-of-sample seasonal validation.
6. Multi-site validation before claims of regional generality.

A model that matches the data it was fitted to is calibrated, not independently validated.

## 6. Determinism and model honesty

- Use explicit units at interfaces.
- Version coefficient sources and calibration datasets.
- Make time step and rounding behavior explicit.
- Preserve mass balance residuals.
- Emit unknown when parameters are missing.
- Do not use random yield or biodiversity bonuses without a causal model and validation.
- Separate calibrated predictions, uncertainty envelopes and observations.

## 7. Scope decision

For v0.1, keep the Rust calculation core independent of the Symtropy workspace. Promote a component into Symtropy only after its interface, deterministic behavior, tests, licensing, and domain owner are clear. This avoids adding a partially specified garden subsystem to the engine's production surface.
