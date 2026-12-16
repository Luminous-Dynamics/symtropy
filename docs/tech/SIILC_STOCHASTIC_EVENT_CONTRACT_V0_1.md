# SIILC stochastic event contract v0.1

**Status:** dependency-free Rust reference model and research protocol; not a production runtime, certification, RNG, cryptographic primitive, or inference engine integration.

**Owning work item:** Symtropy #8100 — STOCH-ASSURE-001.

## Purpose

Define an inference-agnostic contract for stochastic operations at the deterministic replay boundary. The contract makes a stochastic operation identifiable, scoped, budgeted, and auditable without changing Symtropy's physics core or inventing a new random-number generator.

The reference crate lives at crates/tools/siilc-reference/ and owns its own Cargo workspace boundary. It is intentionally excluded from the root Symtropy workspace.

## Semantic event address

An event is addressed by:

(tenant, request, generation, policy_digest, process_epoch, logical_step, operation, purpose, draw_slot)

The draw_slot is the first slot in the event's reserved draw window; draw_capacity reserves that many consecutive slots. The reference rejects zero-sized or overflowing windows. The address excludes worker IDs, thread IDs, batch positions, wall-clock time, and execution order. It identifies a logical stochastic operation; it does not promise that model logits or the selected token remain unchanged when other inputs change.

The operation-purpose registry is closed in v0.1:

| Operation | Purpose |
|---|---|
| DraftProposal | DraftProposal |
| TargetSample | TargetSelection |
| AcceptReject | AcceptanceDecision |
| ResidualSample | ResidualSelection |

An unrecognized pairing is rejected. Extensions require a versioned contract change, not a free-form string from the caller.

## Authorization and quotas

A capability grant binds tenant, principal, request, generation, policy digest, process epoch, logical-step interval, allowed operation-purpose pairs, and maximum event/draw counts.

The reference model checks both:
- principal-wide event and draw budgets; and
- generation-scoped event and draw budgets.

The reference model validates all quota dimensions before mutating its in-memory counters. This is a single-process correctness fixture only. It does not prove atomicity across threads, processes, hosts, or authority services. Production use requires an owner-controlled capability verifier and transactional quota authority. Caller-provided identifiers are scope claims, not authentication.

## Lifecycle

Authorized -> Derived -> Proposed -> Verified -> Committed

An event may instead transition to Rejected before commitment. Committed and rejected states are terminal. Output IDs are unique within one ledger instance. A candidate is committed only when:
- the candidate digest is the output digest;
- a receipt verifier accepts the receipt; and
- an output-release verifier accepts the exact event, receipt, output ID, and digest.

The traits intentionally defer cryptographic verification to an independently configured implementation. No custom hash, signature, key format, or PRNG is introduced.

The in-memory journal records each transition and a projection check reconstructs event states from the ordered transition sequence. It is not a durable or externally anchored ledger.

## Coupling

A coupling operation carries a CouplingPlanRef (identifier plus digest). Acceptance is delegated to a CouplingPlanAuthority; a caller-supplied plan object is not itself authority. This reference model does not implement a registry or its governance.

Domain-separated draws and shared-uniform coupling are different policies. Forcing independence everywhere can break algorithms that require common random numbers. Coupling is valid only when the exact plan reference has been pre-approved by the relevant authority.

## Transactional RNG observation

The adapter reports:
- process epoch;
- generated draw counter; and
- committed draw counter.

Counters must be monotone within a process epoch, and committed draws cannot exceed generated draws. A process-epoch change invalidates a direct delta comparison.

A one-to-one mapping between committed draws and committed tokens is checked only when an adapter supplies a named and digested mapping profile. Without that profile, the contract reports draw deltas without inferring token counts.

## Probability-law assurance

The event contract does not prove that a sampler implements its declared probability distribution. Each adapter must name its algorithm and guarantee. For algorithms claiming exact target-marginal preservation, the separate sampler oracle must test the declared law under controlled logits and random variates, with numerical tolerance and confidence bounds. Intentionally approximate or lossy algorithms must be labelled accordingly; they cannot inherit guarantees from standard rejection sampling.

## Prior art and comparison

- JAX's Threefry and splittable PRNG design already addresses parallel, reproducible random generation: https://docs.jax.dev/en/latest/jep/263-prng.html. SIILC does not claim to invent addressable randomness.
- Established speculative rejection-sampling work already provides target distribution-preservation results: https://proceedings.mlr.press/v202/leviathan23a.html. SIILC's task is to qualify the adapter's declared algorithm and actual implementation, not claim the theorem.
- Current llama.cpp source includes transactional backend RNG paths with generated/committed accounting: https://github.com/ggml-org/llama.cpp/blob/master/src/llama-sampler.cpp. The next stage must pin a commit and measure that behavior through a read-only adapter.
- vLLM documents algorithm-specific speculative-decoding guarantees and distinguishes standard rejection sampling from methods that intentionally relax verification: https://docs.vllm.ai/en/latest/features/speculative_decoding/index.html. Profiles must be algorithm-specific.
- NIST SP 800-90A/B/C remain the relevant foundation for DRBG and entropy-source construction: https://csrc.nist.gov/projects/random-bit-generation. SIILC does not replace these standards or certify an entropy source.

## Non-compensatory benchmark dimensions

Report each dimension separately:
1. semantic event-contract conformance;
2. authorization-before-consumption;
3. principal and generation quota enforcement;
4. operation-purpose and coupling-plan validation;
5. lifecycle and duplicate-commitment safety;
6. generated/committed counter invariants;
7. target-law preservation for algorithms claiming exactness;
8. cross-request noninterference;
9. output release after independent verification;
10. evidence completeness, privacy, and p50/p95/p99 overhead.

No aggregate score may allow throughput or task quality to compensate for an unauthorized stochastic operation or incorrect probability law.

## Explicit limitations

The reference crate is structural logic only. It does not authenticate grants, implement a PRF or entropy source, provide a durable ledger, sign receipts, intercept a real output path, validate GPU behavior, prove cryptographic independence, or establish physical influence. Passing its tests qualifies only the reference model and the declared synthetic fixtures.

## Next qualification gates

1. Run exact-head cargo fmt --check, cargo test, and strict Clippy.
2. Pin a llama.cpp commit and write a read-only adapter for its transactional RNG counters. Do not change inference behavior in the first adapter.
3. Add fixed-logit, controlled-variate probability-law tests against the pinned implementation.
4. Compare matched algorithm profiles with vLLM; keep standard rejection sampling and intentionally approximate methods separate.
5. Only after the Rust contract and independent verifier stabilize, compose with Mycelix authority and evidence-custody owners.
