# Maritime Run Evidence v1

An effects-disabled, read-only evidence adapter for Symtropy's maritime run-evidence handoff (#4276).

This is deliberately not another simulator, scenario engine, resource oracle, quantity ontology, authority engine, provider registry, reservation service, event store, or physical-observation system.

## Why this crate exists

The Mycelix cross-stack golden trace (#5974 / draft PR #6976) has an independent composition oracle, but its owner-result inputs are still declarative synthetic fixtures. A downstream composition test needs a Symtropy-owned result artifact that binds:

- exact scenario, configuration, execution-window, and parameter-profile references;
- exact engine build and capability-profile references;
- source artifacts from owner systems;
- per-constraint result artifacts and outcomes;
- unsupported physical effects and the constraints they affect;
- exact time-step quantity semantics from Symthaea SE-SEM;
- a claim ceiling that cannot be promoted to action authority.

This crate supplies the first contract and deterministic validator. It does not run a maritime physical solver. A fixture marked synthetic remains synthetic.

## Current producer gap

A current-main repository tree audit (18 December 2026) found no path named for maritime, port-call, berth or resource-oracle work in the Symtropy workspace. The generic luminous-sim-core StandardizedReport is not a qualified maritime producer contract. Symtropy #7519 / draft PR #7521 is the most relevant exact time-indexed resource oracle, but that PR remains unmerged and its head is based on an older main. Therefore this crate intentionally stops at a synthetic contract/validator; it does not claim to wrap an owner-qualified maritime solver result.

The next producer milestone requires a current-main, independently qualified solver/result surface. Rebase and qualify the #7519 owner before binding it here. Do not copy its older draft code into this adapter or use the synthetic fixture as a substitute.

## Owner boundaries

| Concern | Canonical owner | What this crate does |
|---|---|---|
| Physical quantities, units, frames and conversions | Symthaea SE-SEM (#4861) | References exact quantity-semantic artifacts; defines no unit ontology |
| Process and capability semantics | Symthaea MFG-PROC (#5686) | Pins a capability-profile artifact; does not redefine capability |
| Provider resource offers and booking | Mycelix MFG-PROC-001B (#6533) and resource owners | References offer/commitment evidence; cannot book or reserve |
| Federated commitments | Symtropy #7528 and Mycelix authority owners | Consumes exact commitment references as inputs; creates none |
| Spatial/source projection | Sol-Atlas #654 and owner-native asset/provenance work | References projections; performs no GIS or source qualification |
| Scenario and physical feasibility | Symtropy owner solvers and #7519 exact oracle | Records run identity and per-constraint results; does not replace a solver |
| Cognitive decision support | Symthaea #11173 | Supplies a bounded input contract for downstream decision support; no action authority |
| Cross-owner composition | Mycelix #5974 / #6976 | Can consume this typed result by exact reference |

The generic luminous-sim-core StandardizedReport is not repurposed: its current summary fields are not a maritime physical-run contract. This crate is a narrow domain adapter, not a new generic simulation report.

## Standards crosswalk

See [the interoperability and benchmark crosswalk](../../../docs/research/MARITIME_RUN_EVIDENCE_INTEROP_CROSSWALK_2026-12-18.md) for the comparison against NIST IR 8536, W3C PROV-O, DCSA Port Call 2.0.0, SLSA v1.2, RFC 8785 and the proposed evaluation programme.

## Critical distinctions

- Provider offer is not calendar availability.
- Calendar availability is not bookable capacity.
- Bookable capacity is not an accepted reservation.
- Reservation is not execution.
- Simulation feasibility is not physical truth.
- Simulation feasibility is not provider commitment.
- Executor acknowledgement is not an observed physical outcome.
- Symthaea recommendation is not authorization.

A result is model-feasible within its declared envelope only when applicability is explicitly within the named model envelope and every required constraint has a definitive satisfied-within-model result. A required violation yields model-infeasible within the declared envelope. Missing, unsupported, not-evaluated or out-of-envelope evidence cannot become feasible.

The disposition is not a scalar score. Per-constraint results remain visible.

## Canonicalization and digest

The canonicalization profile is an RFC 8785 JSON Canonicalization Scheme subset. Object properties are sorted by UTF-16 code units, arrays retain their contractually validated order, floating-point fields are forbidden, and integer values are restricted to the exact safe-integer range. The schema has fixed properties and no free-form maps. The Rust and Python implementations independently emit the canonical bytes for the frozen fixture and compare SHA-256. The digest is content identity only; it is not a signature, issuer authentication, source truth, independent verification or physical attestation.

Quantity values and units are referenced through SE-SEM artifacts. The run-result schema does not copy numeric quantities into an untyped value/unit escape hatch.

## Validation receipt

The CLI emits a separate v1 receipt, governed by `schema/validation-receipt-v1.schema.json`. The receipt binds its own schema ID/version, the input run-evidence schema ID/version, canonicalization profile, run ID, model disposition, input digest and fixed claim ceiling. The receipt is a local validation output; it is not a signed issuer attestation, independent source verification or physical observation.

## Input bounds

The validator CLI rejects files larger than 16 MiB. The contract also caps source references at 4,096, constraints at 1,024, unsupported-physics entries at 1,024, quantity-semantic references per constraint at 128, and affected-constraint references per unsupported phenomenon at 1,024. Artifact paths are limited to 1,024 bytes; owner/repository components are limited to 128 bytes. These are parser/resource limits, not evidence-quality thresholds.

## Validation

From the repository root:

- Run Rust tests with: cargo test --locked -p maritime-run-evidence
- Check formatting with: cargo fmt -p maritime-run-evidence -- --check
- Run strict Clippy with: cargo clippy --locked -p maritime-run-evidence --all-targets -- -D warnings
- Validate and emit a deterministic receipt with: cargo run --locked -p maritime-run-evidence --bin validate-run-evidence -- crates/tools/maritime-run-evidence/fixtures/positive.json
- Install the pinned test-only JSON Schema implementation with: python3 -m pip install jsonschema==4.26.0
- Run both the Draft 2020-12 schema adversarial suite and independent disposition/digest oracle with: python3 -m unittest discover -s crates/tools/maritime-run-evidence/tests -p 'test_*.py'

The fixture is synthetic and uses fictitious source digests and commit IDs. It is a software-contract example, not a real owner artifact.

## Claim ceiling

A valid result establishes only that a declared run-evidence record is structurally and semantically valid under this schema and that its derived disposition follows the named model constraints. It does not establish:

- authenticity or currentness of referenced source records;
- correctness or completeness of any physical model;
- real berth, power, water, vessel or provider capacity;
- accepted booking, legal authority or navigation clearance;
- actual execution, physical delivery, safety or service fulfilment;
- independent source evidence or state-of-the-art superiority.

The next integration gate is to generate a run record from a real, current-main Symtropy scenario/solver path and replace a synthetic owner-result fixture in Mycelix #6976 only after the source owner has separately qualified it.
