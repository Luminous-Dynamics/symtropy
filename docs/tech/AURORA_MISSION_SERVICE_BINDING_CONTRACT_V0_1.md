# AURORA Mission Service Binding Contract v0.1

Parent: Symtropy issue #8188 / parent PR #8190  
Scope: bind mission-level services to canonical subsystem owners, interfaces, acceptance dimensions, fallbacks and evidence state.  
Status: integration contract only; no service is quantitatively closed or qualified for AURORA.

## Why this exists

AURORA's architecture and owner crosswalk already identify canonical subsystem owners. This contract closes the machine-readable gap between mission profiles M0–M4, those owners and the service a crew or mission actually needs. It is not a second ECLSS, resource ledger, fluid solver, habitat BIM, repair scheduler, autonomy controller or propulsion model.

The governing metric is **time-resolved accepted service at the consumer boundary**. A scrubber's gross CO2 throughput is not accepted atmosphere service unless outlet quality, timing, distribution and availability are acceptable. An electrolyzer's output is not delivered oxygen unless purity, pressure, storage and distribution meet the declared use contract. Gross transferred fluid is not accepted cargo until receiver mass, composition, phase and quality are verified.

## Service binding structure

The machine-readable registry records, per service: mission-profile applicability; criticality and canonical subsystem owner domains; requirement references; physical/service boundary and accepted-service dimensions; quantitative closure state, thresholds and explicit open gaps; independent fallback requirement and isolation status; crew-safety credit; and evidence maturity, references, exact-head SHA/workflow run where applicable, claim ceiling and promotion credit.

The JSON Schema checks structural validity. The semantic validator cross-checks owner domains and mission profiles against the canonical registries and enforces fail-closed promotion rules.

## Critical distinction: process metrics vs accepted service

Keep these dimensions separate and report them together:

1. Process conversion/recovery fraction with the denominator and stream boundary.
2. Product quality and contaminant acceptance.
3. Delivered quantity at the point of use.
4. Delivery timing, availability and outage duration.
5. Energy draw and rejected heat, including peak/transient demand.
6. Consumables, spares, packaging, waste and residual disposition.
7. Maintenance, repair and post-maintenance requalification.
8. Measurement uncertainty, calibration and exact physical configuration.

No one percentage substitutes for this vector. No weighted score compensates for an out-of-spec crew product, missing mandatory stream, failed independent fallback or critical hazard.

## Evidence and workflow semantics

- A workflow status of success is meaningful only when bound to the exact 40-hex head SHA and workflow run ID.
- Queued, pending and not-run are not passes and provide no promotion credit.
- A successful software workflow validates the software claim in its scope; it is not physical qualification.
- Source-bounded operational ISS references are not directly transferable as AURORA equipment mass, MTBF, maintenance time or availability.
- Provenance is not calibration or physical truth; state-graph validity is not physical truth; a diagnostic plan is not actuation authority.

## MFECR evidence lineage correction

The evidence register deliberately keeps four different claims apart:

- 2024 ICES-2024-168: preliminary single-cell experimental result up to 27.2% in a serpentine configuration under the published test conditions.
- 2024 ICES-2024-171: 73.19% in a two-cell-in-series digital-twin simulation; this is simulated, not measured two-cell hardware performance.
- 2024 ICES-2024-168 Figure 15: up to 100% idealized process-side theoretical selectivity limit under the all-ethylene branch; not achieved experimental system performance.
- 2021 model / 2026 review: 73% theoretical references have their own stated model/review boundaries and should not be silently merged with the 2024 measured single-cell result.

At AURORA's 100-person reference load of 1.04 kg CO2/person/day, the metabolic CO2 production reference is 104 kg/day. The 1 kg/day MFECR development scale is approximately one-person equivalent, not a 100-person ECLSS solution. Scale-up cannot be inferred by multiplying cells: stack manifolding, flow uniformity, voltage/current distribution, heat, gas separation, product purity, electrolyte circulation, fault isolation, maintenance and redundancy must be validated.

## Open engineering gaps

- M3 and M4 have no accepted total mass, power, thermal, ECLSS, food, spares, maintenance or refuge closure.
- M0 hardware article, metrology and guarded inert-fluid test fixture have not been physically demonstrated by this contract.
- Stream-specific water boundaries and quality criteria need a canonical ECLSS owner baseline.
- Ohalo III is now an on-orbit crop testbed following CRS-25 launch on 29 November 2026; it is not a flight demonstration of full food closure.
- MELiSSA Barcelona is a continuous ground integration pilot; Concordia grey-water performance is a narrower subsystem result, not a fully closed crewed habitat loop.
- FBCO2 maintainability must include service/spare design lineage. A documented 2024 air-save pump failure and replacement mismatch illustrates that configuration/data-transfer errors can dominate nominal component reliability.

## Stop/go policy

v0.1 does not authorize any closed quantitative service state. Future versions may promote a specific service only with: frozen configuration; explicit numerator/denominator and boundary; measured accepted product at the consumer interface; calibration/uncertainty; independent acceptance; energy/thermal/maintenance accounting; fallback/fault evidence; exact-head software receipts where software is involved; and separate physical evidence at the relevant maturity level.

## Research sources

- NASA ECLSS supportability: ICES-2025-127, NASA NTRS 20250003955 — https://ntrs.nasa.gov/citations/20250003955
- NASA FBCO2 recent operational status: ICES-2026-114 — https://ntrs.nasa.gov/citations/20260007665
- NASA Exploration ECLSS ISS testbed: ICES-2026-379 — https://ntrs.nasa.gov/citations/20260003280
- NASA Ohalo III / CRS-25: https://www.nasa.gov/news-release/nasa-cargo-spacecraft-launches-with-new-plant-habitat-to-space-station/
- NASA MFECR measured single-cell research: ICES-2024-168 — https://ntrs.nasa.gov/citations/20240002161
- NASA MFECR digital twin: ICES-2024-171 — https://ntrs.nasa.gov/citations/20240002285
- NASA 2021 MFECR/ELEC model: https://ntrs.nasa.gov/citations/20210000623
- NASA SCOR: https://www.nasa.gov/spacecraft-oxygen-recovery-scor/
- ESA MELiSSA: https://melissafoundation.org/the-melissa-program/ground-demonstration/
- 2026 bioregenerative/ISRU review: https://www.frontiersin.org/journals/microbiology/articles/10.3389/fmicb.2026.1837116/full

## Claim ceiling

This contract is a machine-readable mission integration and evidence-admissibility layer. It does not demonstrate AURORA hardware, a closed ECLSS, human rating, flight readiness, mission feasibility, propulsion performance, MFECR performance at scale, or superiority over NASA/ESA systems.