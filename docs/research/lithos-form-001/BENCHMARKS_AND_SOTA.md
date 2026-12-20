# LITHOS-FORM-001 — Benchmarks and State-of-Practice Comparison

## 1. What “better than SOTA” means here

There is no single state-of-the-art architecture score. The relevant frontier is distributed across shape grammars, parametric design, multi-objective optimization, building performance simulation, BIM/material passports, post-occupancy evaluation, participatory design and structural/material engineering.

A credible LITHOS contribution is not to claim superiority over the whole AEC industry. It is to demonstrate a reproducible workflow that connects form generation, hard constraints, material/tectonic logic, environmental performance, cultural interpretation, construction and measured operation.

## 2. Evidence from the literature and practice

- A 2025 systematic review of 153 performance-driven generative-design studies found concentration on façades, envelopes and single-building massing, with common objectives including energy, daylight and thermal comfort. It identified fragmented metrics, limited cross-case/field validation and reproducibility problems. LITHOS should address these gaps through harmonized metrics, frozen inputs, independent reruns and post-occupancy evidence.
  - https://www.mdpi.com/2075-5309/15/24/4556
- A 2026 performance-driven 3D shape-grammar study demonstrated grammar-based form generation with BIPV performance optimization. This is a direct comparator for performance-coupled grammar, not evidence that a general-purpose civic architecture grammar is solved.
  - https://www.sciencedirect.com/science/article/pii/S0378778826006444
- A 2025 open-access study on digital stone reuse demonstrated a workflow for nesting future cuts around previously used stone geometry, linking material provenance and future architectural expression.
  - https://link.springer.com/article/10.1007/s44150-025-00149-z
- A 2024 Nature research paper demonstrated a digital circular workflow spanning detection, disassembly, distribution, design and deployment of recovered construction materials.
  - https://www.nature.com/articles/s44296-024-00034-8
- A 2025 review on material passports recommends whole-building reuse first, pre-demolition audits, deconstruction plans, standardized material data, design for disassembly, adaptability and loose-fit design.
  - https://www.nature.com/articles/s44296-025-00079-3
- AIA's Design for Discovery framework recommends post-occupancy conversations with occupants and operators, repeated visits, utility data and assessment of comfort, lighting, air quality, acoustics, durability and actual use.
  - https://www.aia.org/design-excellence/aia-framework-for-design-excellence/discovery
- Research on African courtyard architecture identifies useful relationships among compactness, privacy, protected outdoor living, social mix and climate responsiveness; it is a source for inquiry, not a universal African typology.
  - https://www.distantreader.org/stacks/journals/as/as-1739.pdf

## 3. Benchmark suites

All thresholds below are **proposed qualification targets**. They must be calibrated to applicable codes, project brief, climate, occupancy, user research and baseline quality. A target is not a result.

| Suite | Measure | Initial ambition |
|---|---|---|
| Grammar correctness | Invalid rule application | 0 silent acceptance |
| Reproducibility | Same frozen input/seed/toolchain | Identical geometry hash or documented tolerance |
| Constraint safety | Hard-gate violations in accepted set | 0 |
| Diversity | Distinct non-dominated design families | ≥3 genuinely distinct families |
| Trade-off transparency | Pareto set + sensitivity + rank reversals | 100% of finalists |
| Programme fit | Critical adjacencies and room requirements | 100% pass or explicit waiver |
| Accessibility | Principal public functions and routes | 100% qualified equivalent access |
| Symbolic legibility | Participant recognition/interpretation | Measured by subgroup; no imposed universal threshold |
| Cultural legitimacy | Required community/knowledge-holder reviews | 100% completed before motif adoption |
| Daylight | sDA/ASE or applicable local method, glare and task criteria | Project-specific; no one-size target |
| Thermal performance | Occupied comfort hours + heat exposure | Climate- and occupancy-specific |
| Material provenance | Principal materials/components with verified records | 100% |
| Disassembly | Components with documented safe removal/reuse route | Report by mass and value; baseline first |
| Cost | Capital + lifecycle + maintenance + replacement | Independent estimate and sensitivity |
| Operational gap | Predicted vs measured energy/water/comfort | Publish after 12 months operation |
| Adaptability | Time/cost/disruption for specified conversions | Demonstrate at least 2 conversion scenarios |

## 4. Required comparison protocol

Compare against:
1. a competent conventional architect-led reference scheme;
2. a parametric/performance-driven scheme;
3. a grammar-generated scheme;
4. a reclaimed/reused-material scheme where relevant.

Keep programme, site, climate files, occupancy, cost year, code basis and service levels constant. Publish software versions, solver settings, weather data, material assumptions, seeds and exclusions.

Report:
- feasibility and hard-gate pass rates;
- Pareto front and hypervolume only when objective definitions are stable;
- diversity and novelty, not merely count of options;
- simulation runtime and human review time;
- cost and carbon ranges, not false precision;
- sensitivity to weather, occupancy, material availability and prices;
- prediction-to-measurement gaps after construction;
- subgroup outcomes and distributional effects.

## 5. Anti-gaming rules

- No hiding a failed design behind a high weighted score.
- No comparing a high-detail model against a low-detail baseline.
- No changing metric definitions after seeing results without versioning.
- No excluding difficult user groups or inconvenient operating conditions.
- No treating modeled energy as measured energy.
- No treating an architectural render as evidence of buildability.
- No claiming “100-year life” from material reputation alone.
- No treating a material passport as proof of ethical extraction or low embodied carbon.
- Preserve all failed and superseded candidates with reasons.

## 6. Proposed research claim

**Hypothesis:** A provenance-aware, constraint-first, multi-objective architectural grammar can improve design-option diversity and evidence completeness while maintaining or improving programme, climate, material, cost and accessibility performance compared with conventional and parametric baselines.

This is a falsifiable research hypothesis, not an established result. The first evaluation should be a controlled Great Archive design competition.
