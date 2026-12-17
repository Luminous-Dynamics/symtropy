# South African lifeline event replay v0.1

Issue: https://github.com/Luminous-Dynamics/symtropy/issues/8162

This is a source-bounded retrospective evidence fixture for two reported Gauteng bulk-water pumping disruptions (28–29 September 2026) and two later-published Honeydew Tower status-board observations.

## Purpose

Exercise source lineage, source-family dependence, event-time versus publication/board-time semantics, approximate timestamps, expected (not observed) recovery, missingness preservation and the boundary between operator-reported asset status and point-of-use service.

This is an evidence/corpus contribution only. It does not implement a water solver, power-flow solver, service-cascade engine, asset registry, telemetry platform or controller.

## Evidence represented

- Event A: Rand Water statement listing plus a Parys Gazette reproduction. These belong to one source family; the official archive record is catalog-only until the PDF bytes are captured.
- Event B: a secondary report of an approximately 01:20 interruption and a separate quoted municipal-spokesperson report of 04:45 power restoration and approximately six hours of expected pumping-capacity recovery.
- Downstream reported states: WaterSearch's transcription of Johannesburg Water board entries for Honeydew Tower at 13:18 and 20:40 on 29 September. These are tower-board observations, not tap measurements.
- A reported Eikenhof-to-Randburg supply association and a missingness summary. Neither establishes surveyed physical topology or household-level impact.

## Claim boundaries

No household tap pressure, flow, volume, water quality, exact household interruption duration, causal link, calibrated event probability or physical network state is established. The 442-minute difference between the two Honeydew board timestamps is not a continuous outage duration. The 95- and 205-minute event-time differences use approximate/reported timestamps and remain approximate.

The WaterSearch bulk source has rights review required. The fixture contains a small attributed fact set and URLs only; it does not redistribute board images or bulk rows.

## Run

From repository root:

- python3 -m unittest discover -s tests -p 'test_sa_lifeline_event_bundle.py' -v
- python3 tools/validate_sa_lifeline_event_bundle.py research/sa-lifeline-event-replay-001/fixture.json
- python3 tools/validate_sa_lifeline_event_bundle.py research/sa-lifeline-event-replay-001/fixture.json --out /tmp/sa-lifeline-replay-receipt.json

The validator uses only the Python standard library. It emits a deterministic receipt and claim-admission counts; it does not estimate event likelihood or simulate physical service.

## Existing owners composed

- Symtropy #3363: public Johannesburg water evidence baseline.
- Symtropy #5588: reported upstream supply-state adapter.
- Symtropy #3894 / draft PR #3896: service dependency propagation.
- Symtropy #6235 / draft PR #6236: planned work, observed work and delivered-service separation.
- Symtropy #5364: point-of-use water continuity.
- Symtropy #5452: matched resilience evaluation.
- Mycelix #5431 / #6112: water evidence provenance and event-graph validation.

No duplicate implementation of those owners is introduced.

## Research sources

- Rand Water archive: https://www.randwater.co.za/mediastatements.php
- Parys Gazette: https://www.citizen.co.za/parys-gazette/uncategorized/2026/09/28/power-outage-disrupts-water-pumping-operations-to-these-areas/
- MyJHB: https://myjhb.co.za/city-power-outage-at-orlando-station/
- Krugersdorp News: https://www.citizen.co.za/krugersdorp-news/news-headlines/local-municipal-news/2026/09/29/eikenhof-pump-station-power-outage-threatens-mogale-water-supply/
- WaterSearch snapshot: https://watersearch.co.za/reservoir/honeydew-tower?day=2026-09-29
- WaterSearch methodology: https://watersearch.co.za/method
- NIST lifeline guidance (29 Sep 2026): https://www.nist.gov/publications/advancing-resilience-across-lifeline-infrastructure-systems-need-consistent-guidance
