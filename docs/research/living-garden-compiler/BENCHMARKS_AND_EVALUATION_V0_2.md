---
title: Living Garden Compiler Benchmark Protocol
version: 0.2
status: proposed
date: 2026-12-18
---

# Benchmark Protocol v0.2

## 1. Principles

1. Benchmarks are task-specific; don't reduce the product to one score.
2. Freeze data, rules, objectives, seeds, tool versions, compute budget and reference implementation.
3. Split by site and season to avoid leakage.
4. Report failures, missing data, false acceptance and false rejection separately.
5. No model-estimated value may enter a measured-outcome metric.
6. Any target in this document is a research target until achieved in a qualifying run.

## 2. Competitor classes

| Baseline | Task it is suitable to benchmark | Fairness constraint |
|---|---|---|
| Manual landscape/horticulture expert | Feasibility, planting plan, maintenance and usability | Blinded review; same survey, brief and time budget |
| Rule-based planner | Layout feasibility and simple plant spacing | Same species data and constraints |
| Consumer garden planner (e.g., GrowVeg) | Bed layout, crop spacing, rotation, calendar usability | Don't test CAD or ecology outcomes outside its feature scope |
| CAD/GIS landscape workflow (e.g., Vectorworks) | Geometry, terrain, drafting, take-off and spatial documentation | Same input geometry, deliverable definition and expert operator |
| Irrigation design workflow (e.g., Land F/X) | Zone sizing, hydraulics, flow/pressure and schedules | Same equipment assumptions, water source and hydraulic constraints |
| LGC | Cross-domain evidence compilation and measured outcome loop | Report each module separately, plus integrated workflow |

Third-party tools are identified as examples, not benchmarked products. No relative score is implied by their inclusion.

## 3. Geometry corpus

### Static corpus
- 21 frozen hand-authored rectangular cases and 17 polygonal cases (14 topology plus 3 Rust input-contract cases).
- Explicit invalid cases: open rings, self-intersection, hole outside shell, duplicate IDs and non-finite coordinates.
- Supported valid cases: concave parcel, hole containment, multipart site, boundary touch, feature overlap and keep-out conflict.
- Expected topology produced by Shapely/GEOS, not by Rust.

### Seeded corpus
- Seed: 20261218.
- 256 randomized rectangular and 256 randomized polygonal layouts, each with fixed seed 20261218 and fixed generation algorithm/tool version.
- Include varying vertex counts, non-zero and negative origins, component count, holes, feature count, near-collinearity and coordinate scales.
- Keep a disjoint negative corpus with invalid rings and invalid component topology.

### Geometry scoring
Report:
- false-CLEAR, false-BLOCKED and invalid-input acceptance;
- exact issue identity and ordering agreement;
- sensitivity by geometry class;
- runtime p50/p95/p99 for 10/100/1000 vertices and 10/100/1000 features;
- peak memory;
- robustness under input permutation and translation.

Acceptance:
- zero false-CLEAR on frozen hard-negative cases;
- 100% expected result agreement with independent oracle on supported valid fixtures;
- invalid input always rejected with stable error classification;
- no silent geometry repair.

## 4. Site compiler metrics

For each design candidate, record:
- provenance coverage (% constraints with source);
- hard-gate completion (% assessed);
- unassessed hard constraints;
- failed constraints by category;
- feasibility rate;
- number of unique feasible alternatives;
- Pareto hypervolume, spread and evaluation budget;
- time-to-first-feasible;
- sensitivity under survey and mature-size perturbations.

Initial research targets:
- 100% provenance on hard constraints;
- 0 hard constraints implicitly treated as PASS;
- 0 known hard-constraint violations in build-ready outputs;
- >=10% Pareto hypervolume improvement over matched rule-based baseline under identical budget. This is a hypothesis to test.

## 5. Water and food metrics

Use primary outcomes with clear denominator:
- edible kg / net growing m² / season;
- supplemental irrigation L / net growing m² / season;
- supplemental irrigation L / edible kg;
- total labour hours / edible kg;
- harvested fraction by crop and declared edible part;
- crop failure and rejected harvest rate.

Research target: reduce supplemental irrigation L/kg by >=10% while keeping edible yield within 5% of matched baseline. Report interval estimates and treatment adherence.

## 6. Field observation protocol

Use the versioned [Field Measurement Protocol](FIELD_MEASUREMENT_PROTOCOL_V0_1.md) as the minimum data contract. In particular:
- pollinator counts require transect geometry, observation duration, weather, observer/identification level and flower-resource context;
- soil-carbon stock claims require repeatable depth intervals, sampling design and bulk-density treatment; concentration alone is not stock;
- stormwater claims require a defined contributing area, event rainfall, flow/overflow accounting and antecedent soil condition;
- thermal claims require paired calibrated sensors at declared heights and matched time windows;
- edible water productivity requires separately metered irrigation and recorded edible harvest mass.

Do not compare different sampling methods or effort as if they were the same measurement series.

## 7. Ecological performance metrics

Do not create a composite ecological score. Report separate measurements:
- native plant establishment and survival (% by cohort / season);
- flowering and forage continuity (plant taxa × month);
- pollinator visit rate per defined observation effort;
- stormwater retained/infiltrated per rainfall event;
- surface runoff and peak flow where measured;
- thermal degree-hour difference between treated and reference locations;
- soil indicators (e.g., organic carbon) with sample depth, lab, bulk density where relevant, replicate and confidence interval;
- material replacement and maintenance burden.

## 8. Predictive model quality

- Hold out entire sites and seasons.
- Report MAE/RMSE only with unit and baseline comparator.
- Evaluate nominal 90% prediction-interval coverage; research acceptance band 85–95%.
- Report calibration by crop/site/season/measurement-quality tier.
- Compare against persistence, historical seasonal mean, simple ET-based and expert baseline models.
- Report drift and abstention rate.

## 9. Experiment design

### Mulch × irrigation
Randomized complete blocks, 2 × 2 factorial. Pre-register exact mulch type/depth, irrigation treatment, crop/cultivar, plot dimensions, block layout, endpoints, harvest rules, failure rules and analysis.

### Polyculture / LER
Run separately. Include sole-crop controls for every component crop under matched conditions. Report LER and absolute output, water and labour separately.

### Ecological co-benefits
Use baseline and matched/reference areas, stable sensor geometry, seasonal observation windows and preregistered survey effort.

## 9. Evidence qualification

The Rust evidence receipt evaluator requires explicit metric/unit, permitted evidence origin, source-integrity state, coordinate frame, spatial coverage/resolution, time interval, sample count/completeness, instrument calibration and uncertainty where the claim policy requires them.

Benchmark the evidence rules separately from geometry:
- 100% correct classification on the frozen evidence unit suite;
- zero MODEL_ESTIMATE receipts accepted for a policy requiring direct measurements;
- zero missing required fields treated as supported;
- known contradictions dominate missing metadata;
- source digest shape and uncertainty units are validated;
- actual file hashing, URI authentication and sensor-fusion quality remain the responsibility of future ingestion and inference components.

The current implementation includes 21 evidence qualification unit tests within the 75-test crate total. See [the evidence receipt validation report](EVIDENCE_RECEIPT_VALIDATION_REPORT_V0_1.md).

## 10. Composite claim qualification

Benchmark the dependency graph as well as individual evidence receipts:
- zero claim marked SUPPORTED if any mandatory receipt is missing or rejected;
- NOT_SUPPORTED takes precedence over UNASSESSED when both are present;
- duplicate requirement IDs, duplicate receipt IDs, duplicate links and dangling links are rejected;
- per-requirement reason traces are stable and reproducible;
- no multi-receipt fusion is implied by the current one-receipt-per-requirement contract.

The current claim graph has eight unit tests inside the standalone Rust crate. Future qualification requires generated graphs, large evidence sets, deterministic evaluation, explicit many-to-one spatial/temporal aggregation and uncertainty propagation.

## 11. Evidence record

Every qualifying run should record:
- git commit SHA;
- exact fixture dataset digest;
- code/model version;
- all random seeds;
- compiler and package versions;
- geometry oracle and library versions;
- benchmark runner/CPU/OS;
- raw outputs and result digest;
- deviations and exclusions.

No dashboard badge or published metric should outlive its underlying evidence receipt.
