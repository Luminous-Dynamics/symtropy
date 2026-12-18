# AERO Source Universe Attestation v0.1

**Status:** research implementation; synthetic contract only. Not an approved aerospace assurance method.

## Purpose

A change-impact evaluator can correctly compute closure over the graph it receives and still miss a dependency omitted by the source system's export. A read-only obligation census can similarly show that every *derived* obligation has a row without proving that the source query returned every in-scope record.

This adapter introduces an explicit source-inventory boundary. It asks a narrower, falsifiable question:

> For this exact owner, source system, query commitment, projection profile, exclusion policy, snapshot, subject/configuration and historical cutoff, is the enumerated inventory internally consistent and closed according to the source's pagination and sequence evidence?

A positive result is `BOUND_FOR_DECLARED_QUERY`. It is not a claim that the query describes all real-world dependencies, that the source is truthful, or that any engineering claim is accepted.

## Contract

The scope commitment binds owner namespace, source-system reference, claim, subject, configuration, query, projection profile, exclusion policy, historical cutoff and the expected sequence range.

The snapshot supplies:
- a snapshot identifier and creation time;
- atomic-snapshot or contiguous-event-log consistency mode;
- exhausted/open/unknown cursor state and page-count reconciliation;
- per-page input/output cursor commitments, page digests and exact record-reference partitions;
- contiguous page sequence subranges covering the declared source interval;
- a complete record list and an explicit exclusion list.

The owner receipt binds the exact scope, snapshot, ordered page-manifest digest, record and exclusion counts, sequence range, inventory manifest, Merkle root, first-seen chronology and authority effectivity. Every page must connect to its predecessor's output cursor, the first page must start without an input cursor, the last page must terminate without an output cursor, and every inventory reference must occur in exactly one page. The optional reconciliation receipt must come from a distinct observer and match the same query, projection, exclusion policy, page manifest, inventory manifest and exclusion manifest exactly. Matching included records while silently disagreeing about excluded records is a rejection. A different namespace alone does not establish independence: the observer must be independently authorized and must use a separately controlled query/replay path. A scope policy may require that independent reconciliation.

## Dispositions

| Disposition | Meaning |
|---|---|
| `BOUND_FOR_DECLARED_QUERY` | Owner, commitment, snapshot, sequence/page closure, historical receipt and any required independent reconciliation agree for the declared query |
| `INCOMPLETE` | Cursor, page count, sequence continuity or required reconciliation does not close |
| `UNVERIFIED` | Owner receipt, source consistency, authority effectivity or receiver chronology is unverified at the historical cutoff |
| `OUT_OF_SCOPE` | Snapshot consistency or one or more record/exclusion rows do not match the declared scope/range |
| `REJECTED` | Digest, count, owner/query, duplicate, overlap or reconciliation integrity mismatch |

Rejected integrity failures take precedence over other dispositions. Late knowledge cannot backfill a historical cutoff.

## Commitments

Inventory and exclusion manifests use deterministic JSON serialization with the registered `rust-serde-json-struct-order-v1` profile, sorting rows by stable source reference. The inventory Merkle tree sorts records by `record_ref`, uses domain-separated leaves and branches, duplicates the final node at odd-width levels, and has a domain-separated empty root.

The CI-only Python oracle independently reconstructs the page, inventory, exclusion and Merkle commitments. Rust unit tests and the Python oracle exercise the synthetic case and mutation controls. A matching digest establishes byte/semantic commitment under this profile; it does not authenticate a signature or prove a measurement.

The owner and observer receipt bodies are also explicitly serialized and hashed, excluding only their own `receipt_sha256` field and including a receipt-specific schema identifier plus canonicalization profile. The evaluator recomputes both hashes before consuming receipt status, authority, chronology, observer identity or reconciliation counts. See [AERO Source Receipt Content Commitment v0.1](AERO_SOURCE_RECEIPT_COMMITMENT_V0_1.md) for field order, golden vectors and stale-digest controls. This content commitment still does not authenticate the issuer or authorize the receipt; that remains a separate trust-admission requirement.

## Adversarial controls

The baseline and controls cover open cursors, missing pages, disconnected cursor chains, page-digest mutation, sequence gaps, late owner receipts, wrong query commitments, record mutation without receipt refresh, omitted records detected by a distinct observer, missing required reconciliation and order-only permutation.

Generated mutations are controls, not independent statistical episodes. The benchmark must additionally use independently adjudicated source omissions, pagination defects, query-filter errors, event-log gaps and source-system export defects.

## Authority and truth boundaries

Every assessment keeps these flags false:
- global dependency universe proven;
- physical truth established;
- engineering acceptance granted;
- physical work authorized;
- assurance state mutated.

The adapter does not authenticate the owner or observer signatures itself; VERIFIED is an upstream verifier disposition that must be bound to trusted identity and policy outside this crate. It does not establish the correctness of the query predicate, prove that the source system itself is complete, or establish that the physical world is represented by the source. Those require separately trusted source-owner identity, extraction controls, independent audits and domain evidence.

## Planned integration

Do not yet use this result to label arbitrary graph closures as globally complete. A later version may allow a source-universe receipt to support a retained-obligation closure only where the graph's dependency edges are generated from the exact attested inventory and where the relevant owners, projections, relations and temporal windows align. That composition needs its own cross-adapter parity fixtures and mutation tests.

## Reproduction

```bash
python -m pip install "jsonschema==4.23.0"
python tools/aero/validate_source_universe_attestation.py
cargo test --locked --manifest-path Cargo.toml --package symtropy-aero-material-qual
cargo clippy --locked --manifest-path Cargo.toml --package symtropy-aero-material-qual --all-targets -- -D warnings
```
