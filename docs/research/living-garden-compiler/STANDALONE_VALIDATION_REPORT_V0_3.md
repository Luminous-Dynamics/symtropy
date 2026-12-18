---
title: LGC Standalone Validation Report
version: 0.3
status: passed
tested_code_commit: 605d4d62beae9bea82385fbbb7b24ddf73c87552
workflow_run: 50230094628
date: 2026-12-18
---

# LGC Standalone Validation Report v0.3

## Reproducible run

- Tested code commit: `605d4d62beae9bea82385fbbb7b24ddf73c87552`
- CI: [GitHub Actions run 50230094628](https://github.com/Luminous-Dynamics/symtropy/actions/runs/50230094628)
- Pull request: [Luminous-Dynamics/symtropy #8205](https://github.com/Luminous-Dynamics/symtropy/pull/8205)
- Rust: 1.96.0
- Python: 3.12
- Shapely: 2.1.2
- GEOS: 3.13.1
- Random seed: 20261218

## Results

| Gate | Result |
|---|---:|
| Pinned Rust formatting | PASS |
| Rust compilation | PASS |
| Rust unit tests | 83 passed, 0 failed |
| Rectangular fixture integration | 2 passed |
| Polygonal fixture integration | 2 passed |
| Rectangular Shapely/GEOS oracle | 277 / 277 |
| Polygonal Shapely/GEOS topology oracle | 270 / 270 |
| Polygon Rust input-contract checks | 3 passed |
| Randomized rectangular layouts generated | 256 |
| Randomized polygonal layouts generated | 256 |

Both independent geometry verifiers use Shapely 2.1.2 with GEOS 3.13.1. Randomized expected results are generated from GEOS before Rust compilation; Rust is not used to label its own expected outcomes.

## Rust unit-test composition

- 9 calculation tests;
- 10 plant/site feasibility tests;
- 18 rectangular geometry tests;
- 17 polygonal geometry tests;
- 21 evidence receipt qualification tests;
- 8 composite evidence claim graph tests.

Total: 83 unit tests.

## Meaning of the result

For the exact tested code commit:
- all 83 unit tests and four integration tests passed;
- rectangular behavior matched 277 independent geometry cases;
- polygonal behavior matched 270 independent topology cases;
- three additional malformed/application-policy cases were rejected by Rust as expected;
- evidence receipt rules and explicit claim-link composition compiled and passed their unit tests.

The composite claim graph requires one named receipt per named requirement. It does not calculate derived values or fuse multiple sensor measurements. A separate, provenance-preserving calculation stage is still required for ratios such as litres per kilogram.

## Scope limits

This run does not validate:
- any actual property survey, soil sample, water test, food-safety decision or field trial;
- cadastral/legal boundaries, utility detection, easements or building-code compliance;
- terrain, slope, drainage, hydrology, solar access or shadow modelling;
- polygon buffers or true Euclidean clearance distances;
- multi-sensor statistical fusion, spatial interpolation or prediction-interval calibration;
- ecological services or food-security outcomes.

A passing compile establishes conformance to the declared model and fixture corpora, not completeness of the model or the physical truth of an unmeasured site.
