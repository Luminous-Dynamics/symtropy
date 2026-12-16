# Firstlight implementation-to-experience maturity map v0.1

**Status:** source-based maturity review against main SHA 16e823acab71ed3b99ac720f58735e1320941e30. This is not a full production audit.

## Why this map exists

The canonical game design and operations programme are already mature in several areas. The key gap is evidence traceability: which pieces of the original Firstlight experience are represented in the audited headless code, which are only specified, and which require rendered gameplay or human evidence.

Use the existing Design-to-Code Traceability and Feature Readiness Standard. The table below is a source review, not an assertion that a feature is absent from every other branch or private content package.

| Firstlight capability | Evidence in inspected main source | Current maturity interpretation | Next qualification |
|---|---|---|---|
| Headless opening composition | FirstlightSession / FirstlightWorld and canonical seed path | Implemented reference composition | Link each state transition to FL-001 requirements and event evidence |
| Bent Feeder operation | Action state machine, safety sequence, material inventory, outcomes | Implemented domain/reference sequence | Independent physical assumptions review; outcome and failure-path test matrix |
| FC-1 catastrophe | Deterministic catastrophe field and infrastructure state | Implemented domain model / synthetic model | Verify model scope, uncertainty, authored worldline variation and causal coupling |
| Resident agency | Canonical fixture contains one resident with needs/obligations; advance returns ResidentIntent | Intent generation present; full four-NPC autonomy not demonstrated by this path | Run Four-NPC Protocol, action arbitration, memory and absence/revisit scenarios |
| IRIS / Field Deck | Knowledge claims, disclosure filtering, stale-claim handling, hypotheses, device authority checks | Bounded assessment and authority interfaces present | Resolve PR #8051, evidence lineage, purpose-bound export, human legibility/playtest |
| Crawler continuity | Cargo custody/security, capacity and route qualification | Headless mobility/continuity systems present | Qualify physical assumptions and connect to authored mobile-base gameplay |
| App-level Chronicle/events | FirstlightEvent kind+summary; record() appends empty causal parents | Display/event chronology present; causal/replay semantics incomplete | Typed state transitions, direct parents, Chronicle projection |
| Save/persistence | Snapshot, JSONL journal, hash chain, tail handling, anchor check | Basic file persistence/recovery primitives present | Replay-to-snapshot equivalence, atomic generation publication, platform crash tests |
| Firstlight Breaking | Catastrophe state and scenario contracts exist | Design contract and domain model present; complete player-facing event not proven by this source path | Variable outcome playtests and persistent six-category continuity evidence |
| First 40 hours | Canonical journey / milestone documentation and 40h benchmark exist | Experience specified; source path does not prove delivered content or player love | Targeted ten-minute, 1h, 5h, 10h, 40h and 7-day delayed-recall studies |

## The six playable pillars remain the product test

- Traverse
- Investigate
- Transform
- Contend
- Coordinate
- Belong

Do not turn the game into an investigation dashboard. A strong scenario should combine multiple verbs and include preparation, skill expression, immediate feedback, consequences, cooperation and meaningful failure continuation.

## Proposed source-to-evidence workflow

For each existing FL ticket:
1. Identify the canonical requirement ID and exact source owner.
2. Identify the implementation slice and state owner.
3. Define headless acceptance and negative controls.
4. Define rendered/runtime evidence required.
5. Define human questions and playtest cohort.
6. Record feature maturity separately for design, implementation and content.
7. Keep failed/superseded evidence discoverable.

Examples:
- A passing Bent Feeder domain test proves a domain transition under its fixture, not that the action feels good.
- A deterministic Firstlight reference sequence proves same-build reproducibility under its supported profile, not 40-hour persistence.
- Four-NPC simulation tests prove selected behavior under declared scenarios, not that NPCs feel like people to players.
- A Chronicle hash proves bytes match the chain's local hash rule, not that the event caused a later event.
- A snapshot anchor found in a journal does not prove replay reconstructs the snapshot state.

## Immediate milestone recommendation

Make the next playable milestone a compact, authored Firstlight slice using existing owners:
- a place the player can learn and navigate;
- a meaningful first danger and recovery;
- a repair/transform action with a visible before/after consequence;
- a resident with a legible need and independent intent;
- an IRIS/Field Deck observation with explicit uncertainty and privacy;
- one saved, restored and replay-verified continuation;
- one later revisit that shows what changed.

This must remain recognizably Firstlight and must not replace the intended first-two-hour relationship-building and Breaking sequence with a generic technical demo.

## Readiness rule

No single aggregate score. Hard invariants (authority, privacy, event validity, replay integrity, accessibility blockers) are pass/fail. Performance, content quality, player comprehension, emotional attachment and delayed recall are reported separately. Claims about player love require actual human evidence.
