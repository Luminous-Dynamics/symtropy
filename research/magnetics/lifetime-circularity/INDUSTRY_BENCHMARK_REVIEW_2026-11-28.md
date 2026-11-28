# Magnetic manufacturing: industry and SOTA benchmark review

**Programme:** MAG-LIFETIME-CIRCULARITY-001  
**Date:** 28 November 2026  
**Status:** Research synthesis; no Luminous physical motor result is claimed.

## Executive conclusion

The field's strongest practice is fragmented across different evidence types:

- IEC motor-efficiency methods provide repeatable motor-loss measurements at standardized points.
- ISO LCA standards provide a lifecycle framework and reporting/critical-review requirements.
- NIST and research groups are beginning to connect motor design, disassembly, and circular-economy scenarios.
- Motor-topology papers compare PM, ferrite-assisted, SynRM, induction, and wound-field systems, but application assumptions and evidence maturity often differ.
- Recycling studies show that process route, pretreatment, and recovered-product form can dominate circularity impact.
- Design-for-disassembly research is quantifying time and component integrity, but some automation results remain simulations or potential, not deployed industrial lines.

The opportunity is not to publish one more isolated motor-efficiency result. It is to qualify a **matched, service-normalized, lifecycle-aware Pareto frontier** that spans architecture, materials, manufacturing, use, faults, repair, disassembly, and recovery.

## 1. What industry and standards already measure

### Motor efficiency

IEC 60034-2-3:2024 defines specific loss and efficiency testing for converter-fed AC motors, including standardized operating points and interpolation over torque-speed regions. This is a required measurement anchor for comparable motor efficiency work. It does not, by itself, establish lifetime mission energy, field degradation, fault-survivable service, critical-material intensity, or end-of-life recovery.

Reference: IEC 60034-2-3:2024, https://webstore.iec.ch/en/publication/67758

### Life-cycle assessment and declarations

ISO 14040:2006 and ISO 14044:2006 establish LCA principles/framework and requirements/guidelines. ISO 14025:2026 governs environmental product declaration programmes and links EPD work to ISO 14040/14044 LCA. ISO 14072:2024 provides an organizational LCA framework. These are not motor performance standards.

The v0.1 Symtropy evaluator is **not** an ISO-conformant LCA or EPD. It is a deliberately bounded record and interval-comparison engine using only climate-change (kg CO2e) and primary-energy (MJ) indicators. It omits water use, mineral/resource depletion, toxicity, land use, human health, ecosystem impacts, social indicators, and economic indicators. A complete environmental or sustainability claim requires broader goal/scope-appropriate coverage and appropriate review.

References:
- ISO 14040:2006, https://www.iso.org/standard/37456.html
- ISO 14044:2006, https://www.iso.org/standard/38498.html
- ISO 14025:2026, https://www.iso.org/standard/87610.html
- ISO 14072:2024, https://www.iso.org/standard/794ಿಯನ್ನು.html

## 2. What recent research tells us

### Recycling route is an engineering variable

Wang et al. (2025) compare five NdFeB circularity routes. Their reported greenhouse-warming results vary materially by route; pretreatment can account for a meaningful share of process burden. In that study, a higher recycled share does not produce an indefinitely improving climate result. The study-specific threshold must not be generalized to other feedstocks, geographies, energy systems, or product forms.

Reference: Wang et al. (2025), *A critical life cycle assessment of present and potential rare earth circularity routes from permanent magnets*, Resources, Conservation and Recycling 215, 108106. DOI: https://doi.org/10.1016/j.resconrec.2024.108106

### Rare-earth reduction is not automatically lifecycle superiority

Devito et al. (2026) review traction-motor rare-earth reduction across topology, magnets, cores and windings. The review highlights that the use-phase efficiency penalty can erase a manufacturing-stage benefit; one studied comparison retained only about a 0.8% total-life-cycle advantage under its own application assumptions. This is not a universal effect size. It is a warning that a magnet-mass win is insufficient without a matched service-energy comparison.

Reference: Devito et al. (2026), *Rare-Earth Reduction in Electric Traction Motors: A Design-Oriented Review...*, Energies 19(18), 4316. DOI: https://doi.org/10.3390/en19184316

### Ferrite topology evidence has different maturity by claim

Silva et al. (2025) report a 260 kW peak-power ferrite-spoke machine designed for an 18-ton heavy-duty vehicle. The prototype was physically tested at 115 normal operating points. The short-circuit demagnetization and post-fault torque results in that study were design/FEM evidence, not a physically executed short-circuit fault campaign. The distinction is essential: a prototype efficiency map does not validate a simulated fault envelope.

Reference: Silva et al. (2025), IET Electric Power Applications 19(1), e70133. DOI: https://doi.org/10.1049/elp2.70133

### Additive magnets need matched magnetic, not visual, benchmarks

A 2026 review of additive manufacturing for NdFeB reports that surveyed printed materials commonly show lower remanence than conventional sintered anisotropic grades, with magnetic texture and Nd2Fe14B phase preservation important constraints. Additive processes may still win through geometry, material utilization, or integration—but only if the complete motor reaches the same service contract and performance envelope.

Reference: *State-of-the-art additive manufacturing of NdFeB permanent magnets* (2026), Journal of Science: Advanced Materials and Devices. DOI: https://doi.org/10.1016/j.jsamd.2026.101226

### Disassembly is emerging as a first-class design variable

Hamidi et al. (2026) derive a process map from manual Tesla Model Y drive-unit teardown and use robotic simulation to explore automation potential. Their hours-to-minutes result is a potential enabled by custom tooling, not evidence of a deployed automated line. Our benchmark must therefore measure a real process configuration, with operator/tooling assumptions, censoring, and component condition retained.

Reference: Hamidi et al. (2026), *Maximising material recovery from end-of-life electric traction motors via disassembly*, Resources, Conservation and Recycling 234, 109078. DOI: https://doi.org/10.1016/j.resconrec.2026.109078

### Circularity starts at design time

Pérez-Cardona et al. (NIST, 2025) present a parametric motor circular-economy model that links disassembly planning to reuse, remanufacture, recycling, and disposal scenarios in lifecycle inventories. The paper is a methodological precedent for treating disassembly and end-of-life routing as design variables, not an independent performance validation of the Symtropy stack.

### Circularity decision tools must price sequence dependencies

Klein et al. (2026) present a decision tool for circularity of electric traction motors. The study emphasizes the coupled technical, economic, and environmental trade-off: components may retain residual value after cleaning and inspection, but disassembly, preparation, and diagnostics can cost more than reuse value. It also identifies mechanical dependencies that constrain feasible disassembly order. This motivates a precedence-constrained disassembly graph with operation costs, damage risk, diagnostic requirements, and residual value—not simply a stopwatch or theoretical maximum recovery percentage.

Reference: Klein et al. (2026), *Development of a Decision Tool for Assessing the Circularity of Electric Traction Motors*, Procedia CIRP 140, 641–646. DOI: https://doi.org/10.1016/j.procir.2026.05.108

Reference: Pérez-Cardona et al. (2025), *Optimizing Electric Traction Motor Design: Analyzing the Benefits of a Circular Economy*, Journal of Cleaner Production 486. DOI: https://doi.org/10.1016/j.jclepro.2024.144522

## 3. What should count as a fair SOTA comparison

Every candidate and baseline should share:

1. **Application contract:** identical torque-speed envelope, duty-cycle segments, overload duration, cooling, DC bus/inverter constraints, packaging, acoustic/vibration constraints, service mission, and fault envelope.
2. **Optimization budget:** matched design variables, solver/time/compute budget, number of candidate evaluations, engineering effort disclosure, and tuning access.
3. **Test boundary:** identical measurement methods, sensors/calibration, temperature conditioning, mission duration, auxiliary loads, and uncertainty treatment.
4. **Feedstock and manufacturing scope:** explicit source classes, source-lot identifiers, process route, material modification history, production yield, scrap streams, and product acceptance.
5. **Lifecycle scope:** frozen functional unit, geography, grid scenario, allocation method, transport, repair, and end-of-life route.
6. **Evidence maturity:** measured, production-record, published/modelled, simulation, supplier-declared, and synthetic evidence must never be silently mixed.

A literature value copied from a different vehicle class or test boundary is a context reference, not a leaderboard entry.

## 4. Recommended benchmark scorecard

The scorecard should expose each dimension rather than hide it in a weighted aggregate.

| Dimension | Primary metric | Qualification rule |
|---|---|---|
| Motor function | Accepted shaft MWh and torque-speed tracking | Same declared application contract |
| Duty-cycle energy | kWh/MWh input, auxiliary energy, regeneration | Complete ordered mission with thermal continuity |
| Materials | Virgin Nd, Pr, Dy, Tb g/shaft-MWh | Complete element × source-class inventory |
| Manufacturing | Yield, scrap, process energy, lot variation | Independent source-lot/build records |
| Climate / energy | kg CO2e and MJ primary energy / shaft-MWh | Frozen six-stage scope and method digests |
| Reliability | Degraded mission service after declared faults | Physical fault exposure and post-fault mission |
| Recovery | Element-wise recovered mass and route/product form | Qualified #7791 recovery passport |
| Disassembly | P50/P90 elapsed and active-labour time, tool changes, failed/censored steps | Matched physical trials and full denominator |
| Component salvage | Reuse/remanufacture eligibility, integrity retention, damage | Physical post-disassembly qualification |
| Statistics | Type-I error, power, attrition, coverage | Independent lot-pair unit and preregistered design |

## 5. Proposed programme targets

These are internal targets for the research programme, not claims about industry averages.

### Initial differentiation

- At least **10% lower virgin Nd+Pr g per accepted shaft MWh** than a matched NdFeB baseline, with each other registered critical-element intensity non-inferior.
- No degradation beyond preregistered non-inferiority margins for useful service, efficiency, thermal limits, fault survival, or durability.
- No lifecycle climate or primary-energy regression hidden by a reduction in magnet mass. Where a tradeoff exists, report it explicitly.
- **100%** of nonzero secondary, internal-recycled, and direct-reuse streams provenance-bound; **100%** of required material/stage records present.
- **Zero false-safe decisions** across sealed negative controls; incomplete evidence remains Indeterminate or NotComparable.
- For powered cohort claims, use preregistered independent source-lot pairs and retain missingness/attrition in the denominator.

### Stretch differentiation

- **25% lower virgin Nd+Pr g per accepted shaft MWh** while preserving all registered hard limits.
- A robustly improved lifecycle Pareto frontier across GHG, primary energy, the full element vector, fault-survivable service, and recovery quality—not merely a single weighted score.
- Repeated build/source-lot replication and independent external reproduction.
- A measured reduction in P90 disassembly time and active labour without lower component-integrity or downstream acceptance; set the absolute target only after a matched baseline study, rather than claiming another paper's projected minutes result.
- Qualified post-consumer feedstock and repeated closed-loop remanufacturing, with every material loop counted once.

## 6. How to outperform the state of the art

1. **Optimize for service, not coupon properties.** Magnet Br, Hcj, BHmax, magnet mass, and peak efficiency are explanatory variables. The objective is accepted lifetime shaft service under a matched duty/fault contract.
2. **Co-design topology, material, and route.** Ferrite, PMaSynRM, SynRM, induction, wound-field, and NdFeB families should compete under one external contract, but their internal geometry and process route may differ.
3. **Make manufacturing variation part of the design objective.** A nominally superior magnet that fails across source lots is not production superiority. Use independent source-lot/build cohorts and lot-level inference.
4. **Make recoverability upstream.** Grain-boundary diffusion, coatings, densification, binders, bonding, service history, and joining choices affect downstream route eligibility and recovered-product form. Carry these histories into the recovery passport.
5. **Measure the whole circular process.** Disassembly time, component damage, magnetic-property retention, elemental purity, downstream acceptance and remanufacturing must connect to the same BOM and source lot.
6. **Choose experiments by expected decision value.** Use the existing experiment-selection policy infrastructure (#7794/#7798) to select experiments likely to change the Pareto decision, not merely reduce predictive error.
7. **Keep evidence claims calibrated.** Simulation nominates; physical tests qualify; repeated cohorts estimate robustness; independent review supports lifecycle claims.

## 7. Ownership and integration in Symtropy

- #7802: topology and application-contract comparison, with equal optimization budgets.
- #7890: ordered full-duty-cycle service evidence.
- #7913: recovered-feedstock route qualification and mass closure.
- #7916: element-specific virgin material intensity.
- #7918: paired source-lot/build cohort outcomes.
- #7935: fault-survivable architecture and post-fault service.
- #7936: powered paired-lot study designs.
- #7791: recovery passport, route eligibility, process/modification history, stage mass balance, product form/quality, and closed-loop downstream use.
- #7940 / #7952: lifecycle service normalization, bounded impact screen, element-wise virgin/recovery metrics, and robust Pareto comparison.
- #7951: comparative disassembly time/tooling/censoring and component salvage integrity.
- #7794/#7798: experiment-selection policy; use lifecycle/disassembly outputs as qualified outcomes.

## 8. Claim policy

No current Luminous physical motor, magnet, recycling route, or lifecycle result is asserted by this review. All numeric programme targets are prospective. Comparative claims require matched application contracts, frozen boundaries, traceable records, completed exact-head software validation, and appropriate physical testing/independent review.
