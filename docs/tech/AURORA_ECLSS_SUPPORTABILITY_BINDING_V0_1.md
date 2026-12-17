# AURORA ECLSS Supportability Binding v0.1

**AURORA integration owner:** #8188  
**Canonical ECLSS owner:** #4298  
**Implementation reference:** draft PR #4301  
**Research cutoff:** 2026-12-17

## Purpose and boundary

AURORA consumes the ECLSS supportability contract and source-bounded reference records from Symtropy #4298 / PR #4301. It does not create a second life-support reliability model, maintenance scheduler, process-chemistry engine, or biological-loop model.

The decision metric is qualified time-resolved service delivered to the crew, not nominal component uptime or a single percentage-closure score. An output counts only when quantity, quality, storage/distribution and timing satisfy the consumer contract.

## Published ISS reference records

PR #4301 extracts a selected source-bounded subset of ICES-2025-127 and a supplementary register. Its stated source limitations must remain attached:

- Authors report that the reliability dataset is incomplete and that analogies may be used when component data are unavailable.
- The paper describes a larger integrated simulation framework as still under development.
- Raw MADS event history, censoring treatment and complete exposure denominators are not distributed in the public source register.
- Table 1 crew R&R estimates exclude gathering/stowing and depend on location, accessibility and task complexity.
- Table 5 component R&R values are kept distinct from Table 1 crew task estimates.
- MTBF is not a standalone mission failure probability; interpretation depends on duty cycle, installed quantity and model assumptions.

Selected published rows, retained as source references rather than an AURORA equipment bill:

| Component | Published mass | Published reliability/maintenance datum | AURORA interpretation |
|---|---:|---|---|
| WPA catalytic reactor | 57.43 kg | MTBF 27,077 h; operational MTTR 6 h | Source-bounded repair/operational reference; not a 100-person design mass |
| WPA ion-exchange bed | 12.02 kg | MTBF 442,478 h; operational MTTR 0.65 h | Keep MTTR, replacement frequency and consumable life separate |
| WPA pump/separator | 27.58 kg | MTBF 39,429 h; operational MTTR 1.15 h; K-factor 3.26 | Preserve reported K-factor; do not convert it into a probability without source model |
| UPA distillation assembly | 75.57 kg | MTBF 41,376 h; operational MTTR 7 h | Separate the 7 h operational MTTR from the Table 1 crew R&R estimate of 180 min |
| UPA brine filter | 5.35 kg | Preventive R&R interval 60 days; duration 0.17 h | Preventive replacement record, not a stochastic MTBF row |
| UPA purge filter | 1.61 kg | Preventive R&R interval 545 days; duration 0.17 h | Preventive replacement record, not a stochastic MTBF row |
| ACTEX filter | 1.46 kg | 6,750 lb processed or 4 years wetted life; component R&R 0.5 h | Multiple life limits; component R&R is not the Table 1 crew task |
| Brine processor | Not published in selected row | Approximately 10.8 years operational life | Calendar-life reference with source-specific scope |
| Brine processor bladder | Not published in selected row | Disposal within 35 weeks after brine fill | Shelf/calendar constraint; not a throughput capacity |

Selected Table 1 crew task references include 14 h for OGA hydrogen ORU replacement and 19 h 15 min for one combined WPA task grouping. These are task estimates, not per-component MTTR. They exclude gathering/stowing and cannot be directly transferred to a different AURORA layout.

**Primary source:** Chen, Rivas and Rangel, ICES-2025-127 (2025), NASA NTRS 20250003955: https://ntrs.nasa.gov/citations/20250003955

## Binding to AURORA M3 and M4

For M3 (100 people / 180 days) and M4 (100 people / 900 days), consume the canonical #4298 case contract and preserve its stream-specific and supportability semantics. Every subsystem case must bind:

- installed configuration and component count;
- functional dependencies and common-cause dependencies;
- initial condition/age and applicable duty cycle;
- accepted service demand and quality floors;
- published or measured life limits, with source and applicability;
- spare identity, revision, qualification, shelf state, mass and volume;
- diagnosis, crew/robot access, gather/stow, isolation, hands-on R&R, repair and requalification times as separate fields;
- energy, thermal load, consumables, waste and maintenance-induced interruption;
- resupply assumptions and no-resupply interval;
- model uncertainty, evidence gaps and out-of-domain conditions.

Do not scale ISS component masses or maintenance times directly by crew count. AURORA has different scale, layout, duty cycle, redundancy, gravity environment, logistics and maintenance access. Those changes need explicit engineering models and evidence.

## Required AURORA comparisons

1. Fixed-interval preventive maintenance.
2. Reactive maintenance after a detected failure.
3. Condition-based maintenance within an approved service/life envelope.
4. Hybrid policy with independent service-floor and safety constraints.
5. Published/available EMAT or RELISSA comparisons where executable inputs and matched configurations exist.
6. Reproductions of SmartHab stochastic maintenance/spares optimization and the distributionally robust CBM/spares formulation only when their data, assumptions and risk constraints can be matched.
7. Finite-model robust policies when probabilities are unsupported.

For every pair, freeze the component graph, mission timeline, service demand, failure/condition assumptions, sensor quality, spares, crew/robot time, tools, power, heat and compute budget. If the information set differs, report a separate experimental arm.

## Non-compensatory acceptance

Never trade a critical crew-service floor breach for lower spares mass, cost or crew hours in a single scalar score. Report accepted service, unmet demand, product quality, maintenance downtime, spare stockouts, resupply, crew/robot time, energy, heat rejection, residuals and uncertainty separately.

The ECLSS supportability adapter provides no authority for flight control, medical judgment, crew release, or human-rating.