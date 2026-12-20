# LITHOS — Benchmark and Evidence Protocol v0.2

## 1. Benchmark claim

LITHOS will not claim to outperform "the AEC industry" as a whole. The testable claim is narrower:

> Given the same brief, site, climate data, programme, cost year, material availability and performance requirements, does a typed, evidence-carrying grammar make the design process more traceable, reproducible and capable of generating diverse viable alternatives without worsening professional design outcomes?

The comparison must be capable of falsifying the hypothesis.

## 2. Comparison arms

| Arm | Workflow | What it tests |
|---|---|---|
| A | Architect-led reference | A credible professional design baseline |
| B | Established parametric/performance workflow | Current computational design practice |
| C | LITHOS grammar-assisted workflow | Typed operators, rule provenance and fail-closed qualification |
| D | Reuse-first/material-constrained workflow | Design shaped by actual recovered component stock |

The same competent interdisciplinary brief and resources should be provided to all arms. Record participant experience, software access, design hours, specialist hours, compute time, tool versions and exclusions. Avoid comparing a well-resourced LITHOS team with a deliberately under-resourced baseline.

## 3. Great Archive factorial design

Keep tectonic language and spatial parti as separate experimental factors.

**Tectonic factor:**
- Lithic Classicism
- Geological Organicism
- Tectonic Futurism

**Spatial factor:**
- Strata Archive
- Luminous Cloister
- Memory Ring

This creates nine concept cells (3 × 3). Each cell uses the same minimum room schedule, circulation rules, conservation requirements, collection operations, access requirements and site/climate assumptions.

For an initial low-cost study, generate all nine as comparable schematic plans and sections. Advance the most distinct viable alternatives to higher-fidelity modelling. Do not force a single winner if the results reveal genuine Pareto trade-offs.

A second experimental factor can test material availability (virgin/local, reclaimed/available stock, and hybrid), but do not combine all factors into an unmanageable full factorial before the team can support it. Begin with the 3 × 3 composition matrix, then run targeted material scenarios.

## 3A. Optimization efficiency is now a direct SOTA comparator

Recent work demonstrates that optimizer selection can materially change computational cost:

- A 2025 sequential optimization study reported 91.2% fewer function evaluations than exhaustive full-factorial search while recovering the same Pareto-optimal solutions in its tested cases; NSGA-II found 73.5% of global optima under the same evaluation budget.
- A 2026 uncertainty-informed surrogate framework reported 93.8% fewer simulations than exhaustive search in its studied building-performance problem.

These numbers are case-specific and are not transferable guarantees. LITHOS should establish exact enumerable fixtures, compare sequential and surrogate-assisted approaches against NSGA-II and exhaustive baselines, and re-evaluate every finalist with the designated high-fidelity method.

Proposed challenge: at least 95% fewer high-fidelity evaluations on selected benchmark cases while retaining at least 99% epsilon-Pareto recall on exact small/medium fixtures, with zero false acceptance of hard-constraint failures. On realistic Great Archive cases, begin with a ≥90% reduction goal and only claim a higher figure after independent replication and held-out climate/programme testing.

References:
- https://doi.org/10.1016/j.enbuild.2024.115242
- https://doi.org/10.1016/j.enbuild.2026.118417

Full protocol: [OPTIMIZATION_AND_SOTA_PROTOCOL.md](OPTIMIZATION_AND_SOTA_PROTOCOL.md).

## 4. Hard-gate benchmark suite

| Suite | Measure | Qualification ambition |
|---|---|---|
| Rule correctness | Invalid operator, port, parameter and version cases | Zero silent acceptance |
| Determinism | Identical frozen input, seed, rule set and toolchain | Identical canonical artifact output/digest, or explicitly documented nondeterminism |
| Provenance | Every transformation linked to inputs, parameters, version and output | 100% for accepted transformations |
| Hard constraints | Accepted candidates with known hard failures | Zero |
| Unknown handling | Candidates with missing or inconclusive hard evidence | Never label QUALIFIED |
| Input integrity | Units, coordinate reference, source and freshness | Explicit and machine-checkable; unknowns remain unknown |
| Candidate retention | Failed, rejected and superseded candidates | 100% retained with reasons |

The target of zero accepted hard failures is a qualification rule, not a prediction that all generated alternatives will pass. Failed candidates are expected and should remain visible.

## 5. Architecture and human-use metrics

Measure, rather than assume:

- critical room adjacency satisfaction;
- usable-to-gross area and circulation overhead;
- route distance, decision points, wayfinding errors and time-to-destination;
- step-free access to principal public destinations and equivalent experience;
- queueing, event operations, deliveries and staff-only circulation conflicts;
- perceived welcome, dignity, belonging, intimidation, safety and privacy;
- interpretation diversity and disagreement about symbolic meaning;
- use patterns compared with intended programme.

Report distributions and subgroup outcomes. Do not collapse disability, age, language or cultural perspectives into one average. No universal symbolic-recognition threshold is imposed.

## 6. Climate and environmental analysis

Use established metrics and engines rather than inventing a LITHOS-only environmental score.

| Domain | Preferred basis | Required reporting |
|---|---|---|
| Daylight | ANSI/IES LM-83-23 sDA and ASE where applicable; Radiance-based annual studies | Weather file, occupancy hours, sensors/grid, blinds/shading operation, glazing and reflectance assumptions |
| Thermal comfort | Applicable local requirements; ASHRAE 55-2023 or suitable adaptive method where applicable | Occupant assumptions, clothing/metabolic conditions, comfort hours, exceedance duration and uncertainty |
| Energy | EnergyPlus/OpenStudio or validated equivalent | Model version, schedules, envelope, systems, weather, calibration status and end-use breakdown |
| Solar and microclimate | Local climate and validated solar/wind/microclimate tools | Wind boundary conditions, surface properties, external obstructions, season and pedestrian height |
| Water | Local water balance, rainfall/runoff and water-use model | Catchment, storage, reuse, drought assumptions, overflow and maintenance |
| Resilience | Climate hazard and service-continuity scenarios | Heat, flood, drought, smoke/air quality, power/water interruption and recovery time |

Do not compare sDA, ASE, energy intensity or thermal-comfort outputs from different assumptions as if they were directly equivalent. Freeze the analysis protocol first.

## 7. Materials, carbon and circularity

Use whole-life assessment frameworks appropriate to the project jurisdiction. RICS WLCA 2nd edition is a practical cross-industry reference and aligns with EN/ISO built-environment assessment approaches. EU Level(s) includes whole-life carbon, material quantities/lifespans, construction and demolition waste, adaptability, deconstruction, water and indoor-environment indicators.

Minimum outputs:

- material quantities and declared units;
- source and evidence quality;
- product-specific or generic environmental data and age/version;
- lifecycle boundary and modules;
- extraction, processing, transport, installation, use, maintenance, replacement and end-of-life assumptions;
- embodied and operational carbon, reported separately and together;
- recovered/reused mass and value by confidence class;
- components with documented safe disassembly and destination;
- uncertainty ranges and sensitivity to service life, transport and replacement.

A 100% provenance target applies to **principal components in the candidate's material ledger**. It must not be misrepresented as proof that all environmental or ethical claims are verified. Report evidence quality separately.

## 8. Cost and process-efficiency metrics

Record:

- capital cost with estimate class and uncertainty range;
- lifecycle maintenance, cleaning, repair and replacement;
- specialist fabrication and installation premiums;
- construction duration and sequencing risk;
- material price and availability sensitivity;
- design hours, specialist review hours and solver runtime;
- number and proportion of alternatives rejected for preventable errors;
- proportion of finalist claims with adequate evidence;
- time to answer: "why is this element here, what supports it, and how is it repaired or replaced?"

The goal is not maximal option count. It is more viable and understandable options per unit of design and review effort.

## 9. Physical and operational validation ladder

| Level | Evidence | Permitted claim |
|---|---|---|
| 0 | Formal schema and unit tests | Data contract behaves as specified |
| 1 | Synthetic geometric and constraint fixtures | Specific rule/constraint behavior on fixtures |
| 2 | Independent rerun of frozen design package | Reproducible output under declared toolchain |
| 3 | Specialist simulation and independent review | Modelled performance within stated assumptions |
| 4 | Full-scale joint/envelope/stone fragment | Measured prototype behavior for that fragment |
| 5 | Construction quality records and commissioning | As-built and commissioned evidence for the delivered work |
| 6 | Post-occupancy evaluation with utility and user data | Actual operation over the measured period |

Never promote a Level 1 or Level 3 finding into a Level 4–6 claim.

## 10. Initial release targets

These are proposed engineering targets for the research programme, not industry-wide standards or achieved results:

- 0 silent acceptance of malformed rule applications.
- 100% of qualified hard constraints supported by explicit passing evidence.
- 100% deterministic replay of frozen synthetic fixtures.
- At least 3 distinct viable tectonic families and 3 spatial parti families represented before down-selection.
- 100% of principal components have a material passport record and an evidence-quality classification.
- At least 2 future-use or conversion scenarios evaluated for the Great Archive.
- 100% of finalists have Pareto/trade-off, uncertainty and rank-sensitivity reports.
- 12 months of post-occupancy data after a real building enters operation, with repeated occupant/operator engagement.

Do not set a universal target for "best" daylight, temperature, embodied carbon, symbolic meaning, maintenance cost or structural efficiency. These are project- and jurisdiction-dependent and require a qualified baseline.

## 11. Anti-gaming and reporting

- Report hard failures before objective scores.
- Preserve all candidate IDs, rule traces, test failures and exclusions.
- Freeze data, weather files, cost year, code basis and software versions.
- Do not mix schematic and detailed model fidelity in one comparison.
- Publish objective definitions, normalization and sensitivity.
- Show Pareto sets and rank reversals; any weighted score is a stakeholder view, not the verdict.
- Use independent reviewers for structural, fire, access, environmental, cost and material claims.
- Mark every claim as observed, measured, simulated, inferred, proposed or unknown.
- Publish negative results and failed assumptions.

## 12. Decision rule

A LITHOS workflow is an improvement only if it demonstrates a useful combination of:

1. better traceability and evidence completeness;
2. at least comparable viability and professional quality;
3. materially distinct choices rather than cosmetic variants;
4. no degradation in hard safety, access or legal requirements;
5. defensible whole-life environmental and cost trade-offs;
6. lower preventable review burden or fewer avoidable design failures.

If the grammar adds complexity without improving these outcomes, simplify it.
