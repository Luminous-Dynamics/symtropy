# Actor-specific evidence exposure frontier v0.1

## Purpose

This reference adapter distinguishes **what was public** from evidence that a named actor or system endpoint was delivered, ingested, accessed, acknowledged, or attested to know a particular source version and claim set.

It deliberately does not infer cognition, comprehension, attention, intent, or actual reading. Public availability is not actor receipt. A delivery receipt is not a human read. An access event is not comprehension. An acknowledgement is an explicit action, not proof of understanding.

## Temporal model: two independent cutoffs

Every ledger event carries two time windows:

- `occurred_time`: when the underlying delivery/access/acknowledgement is asserted to have happened.
- `recorded_time`: when the audit system durably recorded the event.

Every query carries:

- `decision_at`: historical point whose actor exposure is being reconstructed.
- `audit_as_of`: latest audit-recording time permitted as evidence for that reconstruction.

The accepted modes are:

### `ONLINE_AS_KNOWN`

`audit_as_of == decision_at`. Only records already present in the audit system by the historical decision cutoff may qualify. A delivery alleged to have occurred earlier but recorded later is excluded.

### `RETROSPECTIVE_RECONSTRUCTION`

`audit_as_of > decision_at`. A later-recorded event may support a retrospective claim that exposure occurred before the decision, but it is marked `recorded_after_decision=true`. It must not be inserted into the online information set used to replay the historical decision.

The public frontier's `decision_at` must exactly match the actor frontier's `decision_at`. This prevents joining a public visibility snapshot from one instant to actor exposure at another.

Time windows are inclusive earliest/latest bounds. If the complete event interval is before or at the cutoff, it qualifies temporally; if it is wholly after, it is excluded; if it overlaps the cutoff, the disposition is unresolved. Unknown time stays unknown.

## Exposure evidence types

| Event kind | What it can support | What it cannot support |
|---|---|---|
| `DELIVERY_ACCEPTED` | A named transport endpoint accepted delivery | Human receipt, access, reading or comprehension |
| `INGESTED` | A named system durably recorded the source version | Human exposure |
| `ACCESSED` | Access telemetry recorded an access event | Attention, reading, comprehension or retention |
| `ACKNOWLEDGED` | An actor explicitly acknowledged the exact source/claims | Comprehension or intent beyond the acknowledgement content |
| `ATTESTED_KNOWN` | An actor made an attestation about knowing named claims | Independent proof of cognition |
| `ACCESS_REVOKED` | An access/authorization revocation event is evidenced | Erasure of prior delivery/access history |

Every event binds `actor_id`, `source_id`, exact `source_version_id`, `claim_ids`, channel, occurrence and recording windows, evidence class, verification status, identity-resolution status and evidence-proof metadata.

Only events marked `VERIFIED`, with a matching event/evidence class, verified actor identity, SHA-256 evidence digest and verifier profile ID can qualify. The digest alone is not authentication; the verifier profile is an asserted upstream verification result and must be audited separately in a production system.

Actors are distinct kinds: `HUMAN`, `SYSTEM_ENDPOINT`, `SERVICE_ACCOUNT`, `SHARED_MAILBOX`. A service account or shared mailbox is never silently promoted to a human identity. Identity aliases require separate explicit, verified mapping; no alias merge is performed here.

## Source/version binding

Every event must refer to a source disposition in the public frontier and match its exact `source_version_id`. Claim IDs must belong to that source. A private briefing may expose a claim before its public release; that does not change the public visibility disposition. The output keeps the two facts separate.

The stable `actor_exposure_id` binds the actor and qualified immutable event evidence, but excludes query-specific audit cutoff metadata. The `audit_receipt_sha256` binds the actual query mode, decision time, audit cutoff, exposure ID and excluded-event reasons.

## Output and claim ceiling

The output returns separate per-claim arrays for delivery acceptance, system ingestion, access telemetry, acknowledgement, attestation and access revocation. It deliberately does not collapse these into a single score or inferred knowledge state.

In retrospective mode, `actor_exposure_id` binds all audit-supported evidence, including later-recorded corroboration. **It is not a safe historical policy input.** The separate `decision_time_observable_exposure_id` and `decision_time_claim_exposure` contain only events whose audit records were definitely present by `decision_at`; these are the only exposure outputs suitable for the Sol-Atlas #903 historical online decision boundary. Late records appear in `retrospective_late_corroboration`, and ambiguous record-time intervals appear in `recording_time_ambiguous_events`. The two exposure identities are intentionally separate.

`unexposed_claim_ids` identifies claims for which this ledger establishes none of the listed exposure events. This means **not established by this ledger**, not proof the actor never encountered the information.

The Gauteng event bundle currently contains no qualified actor receipt/access records. The applied result must therefore remain `NOT_ESTABLISHED`; the included actor ledger is explicitly synthetic and is only a code/test fixture.

## Integration boundaries

- Symtropy #8214 / PR #8215 owns public publication/source-version visibility.
- This adapter owns actor/endpoint exposure evidence and bitemporal audit cutoffs.
- Sol-Atlas #903 owns belief-state viability and non-anticipative policy semantics. It should consume an observable evidence key derived from these validated inputs; it must not consume hidden world/model labels.
- Symtropy #1581 owns wall-clock vs logical worldline sequence.
- Symtropy #8069 / PR #8074 owns causal parent closure and replay-to-snapshot semantics.
- Mycelix remains the authority for identity, signatures, custody, consent, retention and policy authorization.

This increment adds no new event store, identity authority, belief solver, physical model, or causal-inference system.

## Benchmark targets

The frozen 30-case panel and 50 local conformance tests target:

- zero false confirmed-exposure results;
- zero post-decision audit-record leakage in online mode;
- zero source-version or claim substitution;
- zero human/system/shared-mailbox identity conflation;
- zero cognition/comprehension inference;
- 100% exact agreement with an independent finite cutoff oracle;
- deterministic replay under input permutation;
- explicit unknown/unresolved outcomes for ambiguous event/record times;
- separate counts by delivery, ingestion, access, acknowledgement and attestation;
- performance profiling at 10², 10⁴ and 10⁶ event histories, with p50/p95 latency and peak memory reported.

These are proposed conformance targets. This reference prototype does not yet provide large-scale performance measurements.


## Initial local microbenchmark (18 December 2026)

A single-process Python 3.13.5 synthetic microbenchmark measured the full `build_actor_frontier` call (fixture construction excluded, including both audit-supported and decision-time identity derivation), with five runs at each size:

| Events | Median | Maximum of five |
|---:|---:|---:|
| 100 | 2.608 ms | 2.873 ms |
| 1,000 | 27.661 ms | 63.559 ms |
| 10,000 | 293.311 ms | 313.229 ms |

The maximum of five is not a reliable p95 estimate. The additional decision-time safe-key derivation increases work relative to an audit-only view; this is deliberate. This is only an initial local reference measurement. It does not include durable I/O, concurrency, network delivery, signature verification or production retention, and it has not been compared with a Rust build, temporal database, symbolic method or industry platform. Full machine-readable record: `benchmarks/LOCAL_MICROBENCH_2026-12-18.json`.


## Temporal proof boundary and planned v0.2 refinement

The v0.1 adapter records two time windows: event occurrence and durable audit recording. This supports a conservative time-reconstructed eligibility view, but it is not by itself proof of the exact observation set consumed by a historical policy run.

Do not silently map the v0.1 durable recorded-time field to OpenTelemetry ObservedTimestamp. OpenTelemetry distinguishes origin event Timestamp from the time an OpenTelemetry collector first observed the event. A collector may receive an event before it is durably committed to the audit store. Future versions should keep these as separate fields:

- `occurred_at`: origin-clock assertion about event occurrence;
- `observed_at`: collector first-observed/received time;
- `committed_at`: authoritative durable commit / transaction time;
- `decision_at`: decision wall-clock time;
- `decision_snapshot_id` or `input_observation_root`: exact consistent data snapshot or canonical observation set actually supplied to the decision consumer.

There is a second distinction: a record that was durably committed before decision_at may still not have been present in the read snapshot used by a lagging replica, cache or policy process. Thus time comparison alone yields ELIGIBLE_BY_TIME, not PRESENT_IN_DECISION_SNAPSHOT or CONSUMED_BY_POLICY.

For a backend such as XTDB, pin and retain its repeatable snapshot token and clock basis. Then bind the exact query, filters, source-version and claim projection, transformation/schema digest, canonical output payload root, policy/solver build, invocation identity and decision record. A database snapshot token establishes the visible database basis; the additional receipt binds that extracted information to the exact consumer input.

The v0.1 field names `decision_time_observable_exposure_id` and `decision_time_claim_exposure` are retained for compatibility, but consumers must interpret them as a conservative time-reconstructed eligibility/observable-set proxy. They are not proof that a particular policy execution actually read or consumed those values. Where an immutable read snapshot or decision-input receipt is absent, preserve that lower evidence strength.

Planned v0.2 dispositions: `ELIGIBLE_BY_TIME`, `PRESENT_IN_DECISION_SNAPSHOT`, `CONSUMED_BY_POLICY`, `LATER_CORROBORATED`, `EXCLUDED`, and `UNRESOLVED`. No v0.1 code capability is implied by this roadmap note.
