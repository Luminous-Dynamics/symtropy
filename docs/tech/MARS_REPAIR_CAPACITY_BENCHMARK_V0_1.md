# MARS-REPAIR-CAPACITY-001 — qualified local repair, manufacturing and requalification v0.1

## The missing capability

A robot-built district is not sustainable merely because it can assemble structures or manufacture a sample part. It must be able to restore critical service after realistic failures, using actual qualified resources and a post-repair acceptance path.

The benchmark asks whether a repair path is genuinely executable within its declared resource and evidence envelope. It distinguishes a stocked imported spare from local manufacture; and both from an unqualified or merely reported repair.

## Composition, not duplication

- Symtropy #1625 owns time-scoped service availability, repair receipts and requalification.
- Symtropy #1773 owns repair task graphs and measured repair burden.
- Symtropy #4298 owns ECLSS supportability, spares and no-resupply sustainment.
- Symtropy #1803 owns resource-to-product accounting and material/energy closure.
- Symtropy #6735 / #6603 own distributed fabrication and microfactory architectures.
- Symthaea #5686 owns manufacturing process/capability/recipe/qualification semantics.
- Mycelix owns inventory, production and evidence lineage.
- Symtropy #8164 owns the mission-level uncrewed commissioning and human-arrival gate.

This benchmark owns the Mars-specific integration experiment only.

## Evidence chain

`current asset + failure -> repair task graph -> available spare or qualified process route -> resource feasibility -> accepted part -> exact-revision repair receipt -> independent system requalification -> candidate restored service`

The evaluator does not turn a production capability into actuation authority. Unknown process/material evidence, a stale qualification, a different component revision, insufficient resource inventory, or a missing system test cannot count as a qualified restoration.

## Capability ladder to investigate

1. Replace with a stocked, qualified imported spare.
2. Repair/rework a part under an approved procedure and independently requalify it.
3. Manufacture non-safety-critical parts locally with qualified machine/material/process and inspection.
4. Manufacture safety-/mission-critical parts only within product-specific qualified envelopes and responsible authority approval.
5. Locally manufacture selected tooling, fixtures and maintenance consumables.
6. Sustain/requalify the production equipment itself, including calibration, wear parts, power and inspection dependencies.

This is not a claim of self-replication. Self-repair and validated manufacturing precede any claim about reproducing productive machinery.

## External baselines

- ISO/ASTM 52966:2026 defines capability levels and resources for additive manufacturing in temporary self-sufficient systems, including personnel, training, infrastructure, materials and part lifecycle: https://www.iso.org/standard/89300.html
- ISO/ASTM 52951:2026 defines AM data packages from design through manufacturing and acceptance. Its detailed requirements are based on metal laser powder-bed fusion; this benchmark borrows the digital-thread and configuration-management principle, not the assumption that every process is covered: https://www.iso.org/standard/76828.html
- MOXIE generated 122 g total oxygen on Mars, reaching 12 g/h at 98% purity or better. It is a genuine Mars in-situ process demonstration, not a production plant or evidence of closed maintenance/supply-chain support: https://science.nasa.gov/resource/the-sound-of-moxie-at-work-on-mars/
- NASA selected fission as the primary surface-power technology for initial crewed Mars missions in its 2024 architecture decision. Backup and supplementary sources remain an open architectural trade: https://www.nasa.gov/wp-content/uploads/2024/12/acr24-mars-surface-power-decision.pdf

## Metrics (separate vector)

- mission-critical repairs with a fully qualified local route;
- mission-critical repairs feasible within time, energy and robot-hour limits;
- imported mass and imported dependency count per restored service;
- first-pass part acceptance and post-repair requalification;
- restoration time split into diagnosis, waiting, production, repair, inspection and test;
- material, consumable, energy, tool-wear and spare-inventory burden;
- common-cause dependencies among redundant cells and service paths;
- false route-admission rate on frozen negative controls;
- exact receipt determinism and evidence provenance completeness.

No composite score. Report the Pareto frontier across accepted service, imported mass, time, energy, spare inventory, and verification burden.

## Initial acceptance targets (proposed, not achieved)

- zero admission of expired/wrong-scope process capability;
- zero admission of wrong asset/component revision;
- zero service restoration without valid independent post-repair test;
- zero false acceptance of missing material, tooling, inspection or energy resources;
- deterministic result under reordering of commutative inventory/evidence inputs;
- every case classified as qualified local, qualified imported, unqualified, resource-infeasible or insufficient-evidence.

## Claim ceiling

The standalone reference contract proves only that the declared route-admission rules behave on synthetic input records. It does not qualify real materials, machines, parts, repair procedures, Mars reliability, a factory, a life-support component, or a physical service.
