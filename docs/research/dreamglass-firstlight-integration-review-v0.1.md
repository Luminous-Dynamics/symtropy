# Dreamglass / Firstlight integration review v0.1

**Review date:** 16 December 2026  
**Reviewed base commit:** 16e823acab71ed3b99ac720f58735e1320941e30

## Decision

Integrate Dreamglass as an investigation and presentation layer over the existing Firstlight product spine. Do not create a second world store, resident database, persistence layer, Chronicle, or game engine.

The `symtropy-firstlight` crate is the authoritative headless composition lane. It already composes the canonical Firstlight world, fixed-step clock, event chain, persistence, residents, IRIS, catastrophe state and Crawler operation. The Old Waterworks Bevy example is a presentation/interaction prototype; product rules belong in the headless app or owned domain crates first.

## Existing owners

| Concern | Existing owner | Dreamglass role |
|---|---|---|
| Canonical opening state | `symtropy-firstlight::FirstlightWorld` | Read-only projection and task adapter |
| Stable IDs, ticks and event envelopes | `symtropy-game-state` | Reuse existing contracts |
| Snapshots and journals | `symtropy-persistence` | Reuse; no parallel save system |
| Resident knowledge and privacy | `symtropy-residents` | Extend existing claim and disclosure contracts |
| Confidence and bounded assessment | `symtropy-iris` | Use IRIS; Symthaea proposes, never self-authorizes |
| Rendering | Bevy / render bridge | Render Glassside, Fleshside and Null Mirage projections |
| Consent and mutation authority | Mycelix boundary | Verify purpose-bound authority when connected |

## Confirmed disclosure defect

At the reviewed base commit, `FirstlightSession::assess_bent_feeder()` inserted the deterministic ID of a `ConsentRequired` resident claim into `consented_claim_ids` unconditionally. This synthesized consent from a known claim ID and allowed IRIS to disclose the claim without an explicit resident consent event.

This branch removes the synthesized grant and leaves the consented set empty at this application boundary. Two regression tests cover ordinary assessment and assessment during `OpeningPhase::Breaking`. The emergency flag remains separate: `LifeSafetyRestricted` and `ConsentRequired` are distinct privacy classes. This is fail-closed until an authenticated consent receipt is integrated.

## Further integration gaps

1. **Chronology is not causality.** `FirstlightSession::record()` appends events with empty `causal_parents`. The hash chain establishes order/integrity under its local model, but does not explain which observations, repairs or authority decisions caused a transition. Add minimal event-specific causal parents; do not label every preceding event a cause.
2. **Snapshot anchor is not state equivalence.** `SaveStore::verify_snapshot_anchor()` checks that the event-head hash appears in the journal. It does not by itself prove that replaying the journal reconstructs the exact serialized snapshot. Add deterministic replay-to-snapshot equivalence and a canonical state digest.
3. **Disclosure is not export permission.** Resident `DisclosureContext` governs reading/disclosure; it does not independently encode export, training, onward-sharing and retention purposes. Do not add memory-export endpoints to Dreamglass until Mycelix purpose-bound capabilities are verified.
4. **Source lineage is incomplete.** Resident claims include source identity, observation time, staleness and privacy, but do not yet identify a shared upstream lineage root. Extend the existing claim contract rather than adding a second epistemic database.
5. **Synthetic topology is not Firstlight topology.** DGM-ENVQUERY's abstract room/door graph is not yet a canonical Firstlight location/access graph. Keep it synthetic until a real canonical relation exists. The first live adapter should query actual Firstlight infrastructure IDs, dependencies, event records and permitted resident disclosures.

## Bevy version correction

The workspace manifest pins Bevy 0.19. Root README build instructions and `ENGINE.md` referred to Bevy 0.18. This branch corrects those documentation references to 0.19; it does not upgrade the engine.

## Recommended implementation order

1. Merge the consent-disclosure correction after Rust CI and review.
2. Add a read-only `FirstlightObservationView` in the existing Firstlight app; never serialize the whole world to agents.
3. Expose only allow-listed local inspection tools over canonical IDs.
4. Add evidence-sufficiency checks over Firstlight observation and event IDs.
5. Add event-specific causal parents and replay-to-snapshot equivalence.
6. Integrate purpose-bound memory export only after Mycelix receipts are verified.
7. Bind the read-only view to Bevy; renderer cannot commit authoritative state.

## Verification boundary

The branch contains the code correction, regression tests, and documentation alignment. Cargo, rustfmt, clippy, repository CI, Bevy runtime, OpenXR, physical exit and human playtesting remain pending. No passing build is claimed by this review.
