# Climate- and source-robust treatment train selection — v0.1

**Parent:** #4958 POTABLE-WATER-TRAIN-BENCH-001  
**Tracking child:** #8239 CLIMATE-ROBUST-WATER-TRAIN-PLANNING-001  
**Quality authority:** Mycelix #6100  
**Process closure:** Symtropy #2152

## Objective

Given a declared service/use profile, qualified treatment-module evidence, source/climate/utility scenarios and lifecycle constraints, identify candidate complete trains that remain engineering-feasible throughout the declared scenario set. Return Pareto alternatives and evidence gaps; do not return a treatment recipe, product endorsement, potability verdict or release authorization.

## Non-duplication

- #4958 owns matched treatment-train performance tests, source challenge protocols and the product-water service boundary.
- This child owns selection/design-space semantics and robust multi-scenario comparison.
- Mycelix #6100 owns raw sample observations and standards-/intended-use-bound assessments.
- Symtropy #2152 owns water/material/energy/residual closure.
- #4959 owns pump/system service; #4977 owns membrane fouling; #5364 owns service continuity.
- Mycelix #6034/#6057/#6025/#6029 own metrology, calibration, measurand and applicability.
- Mycelix #7017 owns global service semantics and household/utility measurement dimensions.

No second quality authority, instrument passport, source registry, water ledger, hydraulic solver, tariff engine or public ledger is introduced.

## Paradigm

Move from `technology label -> nominal removal percentage -> size a unit` to:

`declared use/service floor -> measured source and climate envelope -> qualified module portfolio -> complete train composition -> robust feasibility -> Pareto comparison -> evidence gaps -> physical qualification`

The future qualified comparison unit is water that meets the exact intended-use profile and is evidenced at a named point-of-use service boundary over the declared operating life. Feed, gross throughput, storage inventory, treatment outlet, delivered volume and independently quality-assessed volume remain distinct.

The current T0 selector does not establish quality or actual delivery. Its `service_volume_l_day_lower` is a declared engineering-service lower bound only—not measured or quality-qualified product water. T0 cost/energy per-1,000-L values are fixture-supplied comparison inputs, not verified costs per safe litre. Only a later composition with Mycelix #6100 assessment and point-of-use service evidence may populate the qualified denominator.

## Scenario portfolio

Freeze separate scenario families before evaluating candidates:
- hot-arid / high evaporation / potentially hard or saline source;
- tropical wet-season / episodic turbidity and organic loading;
- seasonal temperate source variability;
- cold/freeze exposure where relevant;
- intermittent grid / low power quality;
- intermittent/low-pressure feed, stagnation and restart;
- source-quality shock / out-of-envelope feed;
- constrained operator skill, laboratory turnaround and spare-part availability;
- household, community and municipal duty profiles.

No universal numeric climate or raw-water ranges are invented. Values must be measured, taken from a qualified protocol, or explicitly marked synthetic.

## Candidate and outcome contract

A candidate pins its complete configuration digest and module references. It must have exactly one outcome per required scenario. Outcomes bind the exact scenario, source, climate, intended-use and jurisdiction IDs/digests, plus evidence class.

Use conservative bounds:
- lower bounds for service volume and availability;
- upper bounds for energy, cost, reject, operator burden and downtime.

A comparison run must use one currency, or an independently specified and versioned currency-conversion profile. Do not compare costs across currencies by silently assuming parity.

## Hard-gate order

1. Validate schema, identifiers, candidate configuration digest and module refs.
2. Require complete scenario coverage; missing or extra outcomes produce indeterminate/incomplete status.
3. Verify exact scenario/source/climate/use/jurisdiction identity and digest bindings.
4. Enforce minimum service volume and availability in every scenario.
5. Enforce energy, lifecycle-cost, reject/residual, operator-capacity and downtime bounds in every scenario.
6. Only engineering-feasible candidates enter the Pareto set.
7. Water quality remains a separate mandatory gate owned by Mycelix #6100 and qualified authorities. This selector never assesses quality and always returns release_authorized=false.

Safety, legal applicability and service floors are non-compensatory. A lower cost or energy value cannot offset a failed or unknown critical quality claim.

## Pareto dimensions

Minimize worst-case upper bounds for kWh/1,000 L, lifecycle cost/1,000 L, reject/1,000 L, operator hours/1,000 L and downtime hours/month. Maximize worst-case lower bounds for profile-conforming service volume/day and availability.

Do not compare candidates evaluated against different scenario-set digests or different per-scenario evidence-class vectors. Report separate Pareto fronts for distinct evidence maturity rather than pooling unlike evidence.

## Industry baselines

Under identical source challenges, service floors, evidence and budgets compare:
1. current approved manual/operator selection;
2. static product lookup/manufacturer-rated selection;
3. conventional single-scenario cost/removal matrix;
4. rule-based source-property screening;
5. process-model-informed module composition;
6. multi-objective Pareto selection with hard gates;
7. robust source/climate/power/maintenance selection;
8. human expert panel with the same evidence and budget.

Publish ablations for source variability, held-out climate profiles, intermittent power, maintenance/spares, residual handling, uncertainty and independent quality assessment.

## Required metrics

Report separate quality, service, hydraulic, closure, energy, operations, economics, resilience, evidence and equity vectors. Quality includes analyte/pathogen-specific claim, method, detection/quantification limit, uncertainty, breakthrough and independent assessment coverage. Service includes point-of-use qualified litres, availability, outages, recovery and worst-served cohort. Economics use only volume that meets the exact intended-use profile.

## Qualification tiers

- T0: schema, synthetic scenario, hard-gate and Pareto semantics.
- T1: clean-water/safe-surrogate component hydraulics; no contaminant or potability claim.
- T2: approved independent laboratory challenge, qualified methods and chain of custody.
- T3: appropriately approved supervised site pilot with independent point-of-use sampling.
- T4: replicated sources, climates, seasons and operators with lifecycle/equity outcomes.

No T0/T1 result establishes treatment efficacy, WHO Scheme performance, SANS 241 compliance or potable safety.

## Proposed targets (not achieved)

- Zero false-safe/false-qualified outcomes in critical negatives.
- Zero Pareto promotion for any candidate failing a hard floor.
- 100% detection of profile/configuration/method/currency substitution.
- 100% reporting of unserved demand, unknown quality volume, reject/residual and unexplained closure.
- At least three candidate train families and two appropriate reference baselines per comparison profile.
- A possible >=20% lifecycle-cost reduction per 1,000 L of independently evidenced profile-conforming output in one matched context, without worsening safety, service, equity, worker safety or residual burden. This is a stretch target, not a result.
- 100% deterministic replay of frozen selection requests.

## Falsification

The approach is not useful if a well-maintained manual/rule-based process matches or beats it under equal evidence and budget; if constraints hide uncertainty rather than produce evidence priorities; if lifecycle burdens erase nominal gains; if benefits do not transfer to held-out climates/sources; or if cost savings worsen quality, service or equity.

## Research basis

- WHO GDWQ, fourth edition with first, second and third addenda (17 June 2026): health-based targets, preventive Water Safety Plans, independent surveillance and stronger small-supply support. https://www.who.int/publications/i/item/9789240121225
- WHO household treatment Scheme results (18 March 2026): 21 additional products in Rounds III–IV and 51 total evaluated; claims remain protocol-specific. https://www.who.int/publications/i/item/9789240112124
- Ninsiima et al. (23 September 2026): systematic review of 131 empirical greywater studies, with strong source/time variability. https://doi.org/10.1007/s42452-026-09559-0
- Residential greywater bench comparison (first published 29 October 2026): synthetic feed and trade-offs between integrated trains; not a field ranking. https://doi.org/10.1111/1752-1688.70162

This document is a preregistered research protocol. It makes no product or field-performance claim.

## Standards and jurisdiction version control

WHO GDWQ 2026 supplies a source-to-consumer Water Safety Plan/risk-management framework; WHO's 2026 Household Water Treatment Scheme results are a microbial product-performance comparator for exact tested claim scope only. NSF/ANSI 42/53/55/58/401 are claim-specific product certification families, not universal safety labels. Each candidate must bind the exact product model/listing, edition/amendment, contaminant or microbial claim, method and test envelope.

For South African scenarios, Government Gazette 52814 (6 June 2025), GN 6292, requires the applicable SANS 241 prescripts, Water Safety Plans, risk-based monitoring and qualified analytical methods. Public sources in 2026 describe SANS 241:2025 as revised, while other publicly accessible pages still describe SANS 241-1/-2:2015 or the earlier draft. This protocol therefore requires an authoritative SABS catalogue/licensed-document check before any SANS numeric limit or edition is encoded. The jurisdiction profile digest is mandatory; there is no global default.

No legal requirement is inferred from a marketing certificate or standard-family label. Local profiles must bind the authority, applicability, effective interval, standard edition/amendments, parameter/method, unit, decision rule and responsible conformity/approval body.

## 14. Reuse the existing water-service T0 evaluator

Symtropy #4978 and draft PR #4962 already provide `tools/water-service-t0`, a Rust evaluator for the shared 23-case synthetic pump, potable-treatment accounting and network-diagnostics corpus, with a separate expected-output oracle and path-filtered workflow.

The selection work must not create a competing general-purpose water-service T0 evaluator. Its eventual executable implementation should be added as a domain module/subcommand or composable extension of that owner-native package after the #4962 interface is reviewed. Reuse:
- the existing 23-case case identities and claim ceiling;
- exact input/manifest/oracle receipt and replay semantics;
- water, marker, pump and diagnostic arithmetic owners;
- the existing path-filtered Rust workflow and exact-head receipt pattern.

The climate-robust selector owns only scenario-set binding, candidate/train configuration evidence, cross-scenario hard-gate feasibility and engineering Pareto comparison. It consumes the water-service outputs and Mycelix #6100 quality assessment; it does not recalculate hydraulic, treatment chemistry or quality performance.

The local Python T0 prototype distributed separately is a development/reference oracle for selection semantics only. It is not a second production evaluator, and it must be reconciled against the Rust package before production use.

