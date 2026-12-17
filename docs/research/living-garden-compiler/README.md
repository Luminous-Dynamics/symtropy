---
title: Living Garden Compiler
version: 0.1
status: research-proposal
date: 2026-12-18
scope: household ecological design, urban food production, ecological measurement, and evidence-qualified planning
---

# Living Garden Compiler

## Thesis

A household garden is a small, managed ecological system. Design it as such: translate household needs and site constraints into feasible, evidence-qualified layouts; then compare predicted outcomes with measured physical outcomes.

The Living Garden Compiler (LGC) is a proposed design-and-evidence system for food, culinary and medicinal-botanical collections, ornamental planting, habitat, soil, water, and household use.

It is not a claim that one universal layout or plant guild is optimal. The objective is to generate a Pareto set of feasible designs and make the trade-offs inspectable.

## Why this belongs near Symtropy

The existing Symtropy biosphere runtime models habitat fields, functional guilds, population cohorts, material flows, disturbance, and ecological transitions. LGC addresses a related but distinct problem:

- Symtropy ecology: deterministic simulation of bounded ecological state and causal consequences.
- LGC: design compilation, real-world site qualification, garden operations, and comparison of predicted versus measured outcomes.

LGC must not silently turn agronomic estimates into physical measurements. Symtropy may consume qualified abstractions or scenario fixtures, but field observations retain their source, method, uncertainty, and physical provenance.

## Design principles

1. **Intent before species.** Start from food, nutrition, beauty, habitat, accessibility, time, budget, and cultural requirements.
2. **Hard constraints before optimization.** Soil and water safety, legal species status, utilities, drainage, access, mature plant dimensions, and site boundaries are feasibility gates.
3. **Pareto optimization, not a universal score.** Report food, nutrition, water, labour, costs, biodiversity, soil, microclimate, resilience, and human experience separately. Household preferences may choose among feasible alternatives, but must not erase the underlying indicators.
4. **Microclimate over generic climate labels.** Use measured sun, shade, wind, cold-air drainage, reflected heat, soil moisture, slope, and runoff.
5. **Succession over annual reset.** Model establishment, maturation, canopy change, perennial survival, and changing labour over multiple years.
6. **Relationships are hypotheses.** A plant interaction is positive, negative, neutral, context-dependent, or unknown; each claim carries mechanism, conditions, source, and replication status.
7. **Two ledgers.** Track physical flows (water, biomass, nutrients, energy, materials) and epistemic status (measured, published, traditional-use record, modelled, or hypothesised).
8. **Distributed ecological value.** Measure both the individual plot and the garden's contribution to habitat connectivity, shade, runoff handling, and neighbourhood networks.
9. **Human care remains sovereign.** Recommendations do not authorise chemical application, species release, medicinal use, or irreversible interventions.
10. **Technology is optional.** A garden must remain operable with paper logs, a rain gauge, a scale, and human judgement. Sensors and AI may improve decisions but must not become a dependency.

## Compiler pipeline

~~~text
Household intent
    -> site survey and uncertainty register
    -> safety / legal / physical feasibility gates
    -> botanical and infrastructure candidate set
    -> spatial and seasonal constraint solver
    -> multiple candidate layouts
    -> predicted resource and performance envelopes
    -> human review and approved work plan
    -> field observations and operation ledger
    -> independent comparison and model update
~~~

Every generated layout should include:
- inputs and their provenance;
- constraints satisfied and unresolved;
- plant identity, source, cultivar/accession where known;
- planting position, expected mature dimensions, and time horizon;
- water, soil, light, and maintenance assumptions;
- evidence class for each claimed function;
- uncertainty and failure modes;
- a monitoring plan and a dated revision history.

## Research questions

- Which combinations of annual food crops, perennials, native habitat and built infrastructure improve multiple outcomes without unacceptable losses?
- How much do site-level microclimates explain within-city differences in crop performance?
- Which plant interactions are repeatable under Highveld heat, rainfall variability, and frost exposure?
- Can the system reduce supplemental irrigation per unit of edible harvest without harming yield, crop quality, or reliability?
- Can perennial establishment reduce recurring labour after accounting for early maintenance and failed plantings?
- Do connected residential gardens provide measurable network benefits beyond the sum of individual plots?
- Which design recommendations remain robust when site measurements and model parameters are uncertain?

## What would count as a breakthrough

A breakthrough is not simply a high yield or a compelling render. It is a method that:
- produces feasible plans for different household sizes and climates;
- exposes trade-offs and uncertainty;
- is reproducible by independent households;
- improves a declared multi-objective performance frontier against matched baselines;
- preserves safety, local ecological suitability, cultural attribution, and human control;
- learns from failed as well as successful gardens.

## Scope boundaries for v0.1

Included:
- Highveld reference requirements;
- site and safety qualification;
- plant and interaction evidence records;
- crop water and rainwater calculations;
- trial and benchmark protocols;
- a small deterministic Rust calculation core;
- a v0.1 site-local geometry kernel for rectangular plot bounds, oriented footprints, mature-size/clearance envelopes, and fail-closed survey evidence.

Not included:
- automated medicinal dosing or treatment recommendations;
- autonomous pesticide or herbicide decisions;
- unverified species recommendations;
- arbitrary cadastral polygons, terrain, hydrology, solar/shadow analysis, or a full CAD/GIS system;
- a full climate or plant-growth simulator;
- claims of food safety without site-specific evidence;
- a claim that the proposed targets have already been achieved.

## Status

Research proposal and prototype specification. The actual Johannesburg property has not been surveyed; no soil or water tests have been performed; no field trial has been planted or measured. All development targets remain hypotheses until validated.
