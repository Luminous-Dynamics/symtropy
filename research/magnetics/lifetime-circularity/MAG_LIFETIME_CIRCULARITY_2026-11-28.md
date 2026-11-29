# Magnetic lifetime circularity protocol

**Programme:** MAG-LIFETIME-CIRCULARITY-001  
**Issue:** #7940  
**Revision:** 0.1-draft  
**Date:** 28 November 2026

## Decision question

For a matched traction-motor application, which candidate delivers required useful shaft service with the lowest defensible virgin critical-material intensity and lifecycle burden, while retaining measured repair and end-of-life recovery outcomes?

## Functional unit and scope

Use accepted useful shaft energy delivered at the motor shaft (MWh) under a preregistered mission and application contract. A candidate must meet the declared minimum service quantity. The comparison freezes application contract, system boundary, allocation method, geography, electricity scenario, and optimization budget.

The v0.1 record model normalizes impacts and virgin-element flows by measured service. Physical measurement is required for service; production/physical evidence is required for material streams. Environmental impact factors may be published or modelled, with method and dataset identity retained. Its impact screen is limited to greenhouse-gas emissions (kg CO2e) and primary energy (MJ) across six stages. It is not a complete life-cycle impact assessment: water use, mineral/resource depletion, toxicity, land use, human health, ecosystem damage and social/economic indicators are out of scope.

## Inventory rules

Every required element must have one explicit inventory row for each source class: virgin, external post-industrial secondary, external post-consumer secondary, internal recycled, and direct reuse. v0.1 freezes all four elements (Nd, Pr, Dy, Tb) and all six lifecycle impact stages; a candidate cannot selectively omit an element or stage. A zero is an explicit recorded zero, not an omitted row. A zero-mass secondary or direct-reuse row does not require provenance; any nonzero mass does.

External secondary, internal-recycled, and direct-reuse inputs require source provenance. Internal recycle must point to its originating scrap event/lot. One provenance record cannot be credited twice for the same element. Feedstock provenance and current-product end-of-life recovery are different lifecycles and must not be netted together.

## Impact stages and allocation

The six required v0.1 impact stages are materials, manufacturing, transport, use, repair, and end of life. Each stage has one aggregate record with greenhouse-gas impact (kg CO2e) and primary energy (MJ).

Negative stage totals are rejected in v0.1. Avoided-burden, substitution, and offset credits are deliberately out of scope until functional equivalence, allocation, additionality, and loop-counting rules are independently specified. Recovery yield is reported separately rather than deducted from current-product impact. Cost/techno-economic assessment and supply-risk scoring are not implemented in v0.1; they require distinct currency/base-year/region assumptions and a declared supply-risk methodology, and must not be inferred from the physical inventory.

## Recovery-passport boundary

The existing #7791 recovery passport owns feedstock provenance, process/modification history, route eligibility, detailed stage-level mass closure, output product form and quality, and qualified downstream reuse/remanufacture genealogy. Each recovery event summarized here must bind to that passport by ID/digest and to a digest-bound elemental-composition record. A non-qualified or synthetic passport cannot qualify a physical lifecycle record. The lifecycle evaluator only checks the referenced disposition and uses the passport-derived element-specific mass summaries; it does not duplicate the upstream route or stage mass-balance evaluator.


## Decision logic

Service entirely above the minimum is admissible; entirely below is failure; crossing the minimum is indeterminate. Every registered material/source combination and impact stage is mandatory. Missing rows remain unknown.

All metrics are conservative intervals. The comparison reports candidate-dominant, baseline-dominant, tradeoff, indeterminate, or not-comparable. Dominance requires no worse performance on every registered metric and strict interval separation on at least one. Overlap cannot establish superiority.

## Benchmark matrix

Compare matched candidates:
- NdFeB baseline with declared virgin feedstock;
- NdFeB with post-industrial secondary feedstock;
- NdFeB with post-consumer recovered feedstock;
- ferrite-assisted PMaSynRM;
- SynRM, induction, wound-field synchronous, and other magnet-free architectures where comparable application envelopes are available.

Use the same application contract, performance constraints, optimization budget, test boundaries, grid/duty scenario, and service requirement. Retain physical and evidence maturity for each candidate. Include genuinely rare-earth-free families such as ferrite-assisted PMaSynRM, SynRM, induction and wound-field architectures; do not require nonzero rare-earth recovery on a design that explicitly contains none.

Report kg CO2e / shaft MWh; MJ primary energy / shaft MWh; virgin Nd, Pr, Dy, Tb g / shaft MWh; total virgin registered critical material g / shaft MWh; recovery yield by element and route; repair/remanufacture yield, disassembly time, and downtime when measured; and break-even surfaces over grid carbon intensity, duty cycle, lifetime, and feedstock provenance.

## Validation ladder

- C0: schema, scope, and identity controls.
- C1: deterministic synthetic fixtures and known-answer interval arithmetic.
- C2: negative controls for missing rows, duplicate provenance, and scope substitution.
- C3: independently measured service and production records.
- C4: matched candidate/baseline physical duty cycles.
- C5: independently reviewed lifecycle model and uncertainty analysis.
- C6: repeated source-lot/build cohorts and external replication.

No v0.1 synthetic fixture establishes physical performance, LCA conformity, or superiority.

## Standards and research anchors

- ISO 14040:2006, current after confirmation in 2022: LCA principles and framework.
- ISO 14044:2006, current after confirmation in 2022: LCA requirements and guidelines.
- ISO 14025:2026: Environmental Product Declaration programme and EPD requirements; applies ISO 14040/14044 LCA in EPD development.
- IEC 60034-2-3:2024: converter-fed motor loss and efficiency test methods, including seven standardized operating points and interpolation. Use as a motor measurement anchor, not a complete lifecycle protocol.
- Pérez-Cardona et al. (NIST, 2025): parametric circular-economy design model integrating disassembly planning and end-of-life routes into lifecycle inventories.
- Wang et al. (2025): comparative LCA of five NdFeB recycling processes, DOI 10.1016/j.resconrec.2024.108106.
- End-of-life permanent magnet recycling review (2026), DOI 10.1016/j.jece.2025.120928.
- Liu et al. (2026), reduced-rare-earth traction motor structural design review, DOI 10.3389/fmech.2026.1957624.
- Maximising material recovery from end-of-life electric traction motors via disassembly (2026), DOI 10.1016/j.resconrec.2026.109078.

Standards alignment is not a conformity claim. The evaluator is not an LCA software product or third-party critical review.

## Claim ceiling

No SOTA claim, product superiority, physical lifecycle performance, cost advantage, certification, or standards conformity is made by this synthetic evaluator. Real claims require measured service, auditable inventories, declared impact methods, uncertainty analysis, and independent critical review.
