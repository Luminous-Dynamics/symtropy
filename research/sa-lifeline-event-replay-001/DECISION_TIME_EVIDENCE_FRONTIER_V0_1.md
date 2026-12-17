# Decision-Time Evidence Frontier v0.1

Issue: [Symtropy #8214](https://github.com/Luminous-Dynamics/symtropy/issues/8214)  
Parent evidence bundle: [Symtropy #8162 / draft PR #8163](https://github.com/Luminous-Dynamics/symtropy/pull/8163)  
Consumer boundary: [Sol-Atlas #903 — belief-state viability](https://github.com/Luminous-Dynamics/sol-atlas-leptos/issues/903)

## Purpose

Build the evidence set that could have been publicly available at a declared decision time, using source publication/release time rather than event time. The output is an observation-history adapter for downstream partial-observation evaluation. It is not a new event store, state engine, causal model, water model, or belief-state solver.

## Critical distinction: event time is not knowledge time

A source may describe an event that happened earlier than the source's publication. For example, the MyJHB article is dated 30 September 2026 while describing an Eikenhof event at approximately 01:20 on 29 September. It must not enter a 29 September decision frontier merely because its event time is on 29 September. The source page displays its publication date as 30 September. [Source](https://myjhb.co.za/city-power-outage-at-orlando-station/).

The Parys Gazette page displays 28 September 2026 and describes the earlier Zuikerbosch/Lethabo interruption. Its times are approximate and the additional four-hour recovery is an expectation, not an observed recovery. [Source](https://www.citizen.co.za/parys-gazette/uncategorized/2026/09/28/power-outage-disrupts-water-pumping-operations-to-these-areas/).

The Krugersdorp News page displays 29 September 2026 and quotes a municipal spokesperson about restoration at 04:45 and an approximately six-hour expectation for full pumping capacity. [Source](https://www.citizen.co.za/krugersdorp-news/news-headlines/local-municipal-news/2026/09/29/eikenhof-pump-station-power-outage-threatens-mogale-water-supply/).

## Source revision identity matters too

The frozen event-bundle fixture identifies the WaterSearch snapshot as release `2026-10-27-cd911249`. The live page now reports a later release, `2026-12-17-41991fa1`, and still includes the historical 29 September Honeydew Tower board observations. The current page states that its data are from Johannesburg Water boards, not measurements at household taps. [Current page and revision identity](https://watersearch.co.za/reservoir/honeydew-tower?day=2026-09-29).

These are two different source revisions. The December release must not silently replace the October revision when reconstructing what was publicly available in October. The October version ID/date is inherited from the existing event fixture, but its raw bytes and historical release page were not captured; therefore its publication date is a source-bundle metadata claim, not independently byte-verified source availability. The December release is recorded as supplemental and is not bound to the frozen claims. Neither revision is claimed byte-authentic by this adapter.

This yields a versioned frontier rather than a URL-only frontier:

`(source_id, source_family_id, source_version_id, publication_window, claims)`

A changed source revision changes the observable-history identity, even when the URL and event-time claims appear unchanged. A `source_version_id` is a version locator, not a substitute for capturing and hashing the underlying source bytes.

## Date-only availability semantics

For a publication date `D` in `Africa/Johannesburg`, define the conservative half-open window:

`[D 00:00:00+02:00, (D+1) 00:00:00+02:00)`

A source is `PUBLICLY_AVAILABLE_BY` only when the decision timestamp is at or after the exclusive upper bound. During the date itself, its publication time is not precise enough to establish that it had already appeared; status is `PUBLICATION_TIME_UNRESOLVED`. Before the date it is `NOT_YET_PUBLIC`. Sources with no publication date remain `AVAILABILITY_UNKNOWN`.

This is deliberately conservative. It prevents a date-only page timestamp from being converted into an invented time of day. Public availability does not establish that a particular operator, authority, or individual actually received or used the source.

## Evidence semantics preserved

- A republication stays in its source family and does not count as an independent primary confirmation.
- Event timestamps keep their precision/approximation labels.
- Recovery expectations remain expectations, not observations.
- Reservoir/tower board states remain reported asset states, not tap measurements.
- Reported network associations do not become surveyed physical topology.
- A missing report remains missing, not normal supply.
- Hidden world/model labels are not included in the observable-history ID.

## Interfaces

Input:
- frozen source-bounded event bundle;
- source-availability manifest with exact `source_version_id` per source;
- decision timestamp with explicit UTC offset matching the bundle timezone.

Output:
- per-source availability dispositions and date windows;
- visible claims retaining evidence class, scope, boundary, limitations and source-version identity;
- excluded claim reasons;
- source-family count without republication inflation;
- canonical `observable_history_id` derived from visible claims, source-family lineage and source-version identity;
- independent `frontier_sha256` covering the query timestamp and disposition report;
- supplemental later revisions explicitly marked as not bound to frozen bundle claims.

The `observable_history_id` excludes the decision timestamp itself. Two decision timestamps that expose exactly the same versioned claim set must produce the same observation-history identity. The frontier receipt digest may differ because it records the query.

## Qualification

The Python reference implementation uses only the standard library. Tests include exact calendar-boundary checks, event/publication-time separation, unknown availability, revision identity, source-family clustering, input-order invariance, claim-ceiling preservation, and a finite independent date-window oracle sweep.

This adapter does not prove actual actor knowledge, causal influence, hydraulic topology, household service, source-byte authenticity, or legal rights to redistribute the source. It supplies a conservative and replayable public-evidence frontier for the finite bundle only.
