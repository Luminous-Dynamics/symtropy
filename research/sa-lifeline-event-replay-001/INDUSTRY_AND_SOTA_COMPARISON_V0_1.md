# Industry and state-of-the-art comparison — Actor Exposure Frontier v0.1

Research snapshot: 18 December 2026. This is a capability comparison, not an empirical vendor ranking.

## The honest positioning

The actor-exposure adapter is **not a temporal database** and should not replace one. It is a small, domain-specific semantic contract and reference oracle that can run above an event store or bitemporal database.

The competitive opportunity is not that existing databases cannot store these events. They can. The missing contribution we are trying to qualify is the precise composition of:

1. source publication and version identity;
2. event occurrence time;
3. audit transaction/recording time;
4. actor/endpoint identity class;
5. delivery, ingestion, access, acknowledgement and attestation evidence classes;
6. historical decision time and a separate audit cutoff;
7. exact claim/source-version binding;
8. non-anticipative observable-history output for a downstream belief-state solver.

## Relevant existing systems and standards

| System / standard | Established capability | Correct relationship to this work |
|---|---|---|
| XTDB | Built-in bitemporal system/transaction and valid-time histories, immutable versioned records and point-in-time queries. | Strong storage/query baseline. Store the event ledger in XTDB if useful; implement exposure semantics as tested query/application logic. Do not rebuild its database engine. |
| Datomic | Immutable database values and `as-of` views over transaction history / basis time. | Useful transaction-time audit baseline. Domain exposure classes and actor-vs-endpoint semantics remain application contracts. |
| SQL:2011 temporal patterns / PostgreSQL range-based implementations | Application/valid time and system/transaction time can be modeled with temporal columns/ranges. | Strong relational baseline; measure whether application SQL preserves the same two-cutoff behavior and corrections. |
| W3C PROV-O | Interoperable Entity, Activity and Agent provenance vocabulary. | Use for provenance interchange, not as an execution-time temporal query engine or proof of cognition. |
| ISO/IEC 30188:2026 | Digital-twin reference architecture. | Architecture alignment and separation of concerns. It does not itself define the actor-exposure semantics here. |
| ISO 23247-6:2026 | Integrated, unified and federated digital-twin composition. | Supports federation/composition across component twins. Our layer should expose an interoperable evidence contract, not a competing twin-composition framework. |

Primary references:

- XTDB overview: https://docs.xtdb.com/intro/what-is-xtdb.html
- XTDB bitemporal time semantics: https://docs.xtdb.com/about/time-in-xtdb.html
- XTDB temporal columns: https://docs.xtdb.com/concepts/key-concepts.html
- Datomic `as-of`: https://docs.datomic.com/reference/filters.html
- PostgreSQL SQL:2011 temporal overview: https://wiki.postgresql.org/wiki/SQL2011Temporal
- W3C PROV-O: https://www.w3.org/TR/prov-o/
- ISO/IEC 30188:2026: https://www.iso.org/standard/53308.html
- ISO 23247-6:2026: https://www.iso.org/standard/87426.html

## What is actually novel here?

The individual ideas are not novel: bitemporal storage, immutable event histories, delivery receipts, access telemetry, agent provenance and `as-of` querying all exist.

The research contribution must therefore be a **matched, executable qualification contract** and an independently checked composition—not a claim of inventing bitemporality or actor access logs.

The most distinctive testable properties are:

- **Two-cutoff reconstruction:** `decision_at` and `audit_as_of` stay independent. Late-arriving evidence can support a retrospective audit but cannot leak into an online historical decision.
- **Exposure-class non-equivalence:** transport delivery, system ingestion, access telemetry, acknowledgement and attestation remain distinct; no implicit promotion occurs.
- **Version-bound receipt:** the actor event binds the exact source version and claim set, not merely a mutable URL.
- **Identity-bound subject:** a human, system endpoint, service account and shared mailbox are never silently merged.
- **Public/private separation:** public availability is separate from private channel delivery; neither implies the other.
- **Evidence-to-policy bridge:** only qualified, decision-time-observable evidence enters the observation-history key consumed by Sol-Atlas #903.

## Matched benchmark plan

All baselines must receive the same source/actor fixture, event-time intervals, recording-time intervals, source versions, actor identities and query cutoffs.

### Baselines

1. Naive single-timestamp filter (`event_time <= T`), diagnostic only.
2. Two-timestamp application query (`occurred_at <= decision_at AND recorded_at <= audit_as_of`).
3. SQL range/system-versioned implementation.
4. XTDB valid-time + system-time query.
5. Datomic transaction `as-of` plus application-level event/valid-time filter.
6. This reference adapter.

Do not call a baseline inferior because it lacks a built-in actor-exposure vocabulary if it can express the same semantics with schema and query logic. Compare implementation complexity, correctness, latency, storage and operational burden on matched cases.

### Correctness metrics

- Exact disposition agreement with independent cutoff oracle.
- False-confirmed delivery/access/acknowledgement rate on hard negatives.
- Post-decision audit-record leakage rate.
- Incorrect source-version/claim binding rate.
- Actor/endpoint identity conflation rate.
- Time-window unresolved handling.
- Historical result mutation after appending late evidence or corrections.
- Stable exposure identity under input permutation and unrelated query-cutoff changes.
- Complete lineage/evidence-verifier profile coverage.

Acceptance targets: 100% exact agreement on frozen finite cases; zero false confirmed-exposure results; zero online future-record leakage; zero source-version/claim substitution; zero identity conflation; zero cognition/comprehension inference.

### Performance and scaling

The current Python prototype was measured on one local container (18 December 2026), with five runs per size: 100 events median 2.608 ms, 1,000 events 27.661 ms, 10,000 events 293.311 ms. The measured call derives both audit-supported and decision-time-safe exposure identities. Maximum-of-five values are recorded; five samples are not enough for a stable p95. See `LOCAL_MICROBENCH_2026-12-18.json`.

Next performance qualification should compare:

- cold and warm query latency;
- p50/p95/p99 over at least 100 independent runs after warm-up;
- 10², 10⁴, 10⁵ and 10⁶ events;
- append throughput with out-of-order arrival;
- late correction/append cost;
- index size and retained bytes per event;
- single-actor and many-actor workloads;
- source-family and source-version fan-out;
- query fanout by claim count;
- memory and CPU per million events.

A candidate Rust implementation target (hypothesis, not current result): p95 below 50 ms at 10⁴ events, below 500 ms at 10⁵ and below 5 s at 10⁶ on a documented single-core reference host, with exact oracle agreement and no dropped/optimistically classified event. Revisit these targets after measuring XTDB and SQL baselines on the same machine and schema.

## Standards and composability

- Use PROV-O-style Entity/Activity/Agent mappings when exporting evidence lineage.
- Use a bitemporal store such as XTDB or an equivalently qualified relational implementation for persistence and as-of queries where appropriate.
- Use the ISO/IEC 30188 architecture views to keep evidence adapters, storage, simulation, visualization and decision authority separate.
- Use ISO 23247-6 composition concepts for integrated/unified/federated digital-twin boundaries.
- Keep Mycelix as authority for identities, signatures, consent, custody and retention rules.

## Claim ceiling

No measured advantage over XTDB, Datomic, PostgreSQL, Palantir, Azure or another industry platform is established. No actual human knowledge, reading, comprehension or intent is measured. The actor ledger and microbenchmark are synthetic. The real Gauteng source bundle contains no verified actor receipt/access logs, so applied actor exposure remains NOT_ESTABLISHED.

