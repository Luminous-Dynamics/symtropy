# Stochastic Inference Assurance: Research and Validation Protocol

**Status:** reference-contract research; no production inference integration claimed  
**Owner:** Symtropy research tooling  
**Related:** [STOCH-ASSURE-001](https://github.com/Luminous-Dynamics/symtropy/issues/8100), [replay/checkpoint qualification #8075](https://github.com/Luminous-Dynamics/symtropy/issues/8075), [canonical transition envelope #8091](https://github.com/Luminous-Dynamics/symtropy/issues/8091), [independent COSE/Ed25519 verifier #8098](https://github.com/Luminous-Dynamics/symtropy/issues/8098)

## 1. Research question

Can a stochastic operation in an AI inference pipeline be assigned an explicit semantic identity, authorized before consumption, evaluated under a declared algorithmic probability contract, and connected to an independently verifiable output lifecycle?

The research target is not a new random-number generator. It is an inference-specific assurance layer above established entropy sources, DRBGs, counter-based generators and sampler algorithms.

A generation output may depend on several distinct causes:

- model logits and context;
- sampler transformations and numerical precision;
- the random variate and its source;
- speculative draft/accept/reject/rollback logic;
- shared caches and scheduling;
- output formatting, buffering and transport.

An observed token difference is not sufficient evidence that randomness changed. Causal attribution requires holding the other inputs fixed or recording them at the relevant boundary.

## 2. Scope and prior-art boundary

This work deliberately does **not** claim to invent:

- counter-based or addressable randomness;
- functional PRNG splitting;
- transactional RNG sampling;
- speculative rejection sampling;
- cryptographic randomness or signature schemes;
- durable append-only ledgers;
- a production inference security boundary.

Relevant prior art:

1. **JAX PRNG design.** JAX's Threefry-based splittable PRNG design addresses parallel computation, reproducibility and independence from execution ordering. SIILC's research question is how to connect semantic inference events, authority, sampler contracts and verifiable lifecycle evidence to such primitives.  
   - https://docs.jax.dev/en/latest/jep/263-prng.html
   - https://docs.jax.dev/en/latest/jax.random.html

2. **llama.cpp transactional backend sampling.** Re-inspected at upstream `master` commit `db1abdd89d154a3cdd3261c233529c86267b123e` (2026-12-16). The exact source blobs inspected were:
   - `src/llama-sampler.cpp`: `d8cd441a55838e9b5b53ecf23a0f2be901787504`
   - `common/sampling.cpp`: `078bfd984f424573199841633a7fb419ea5d5591`
   - `tools/server/server-context.cpp`: `63150cf2fa069954afe97bbd1339d829bcad7b2a`

   In `src/llama-sampler.cpp`, the private `llama_sampler_dist` structure has `std::mt19937` state, a temporary `rng_backend`, `backend_transactional`, and separate `n_backend_draws_generated` / `n_backend_draws_committed` counters. Backend transactional mode is enabled for multi-output-per-sequence sampling; backend input generation draws from the temporary stream and increments the generated counter, while accept calls advance the committed stream only while generated draws remain uncommitted. This is prior art to measure, not a SIILC invention.

   The adapter must not collapse this into one generic "sampler RNG" stream. `common/sampling.cpp` implements standard speculative rejection sampling with its own `common_sampler` RNG for acceptance uniforms and residual draws, separate from the backend `llama_sampler_dist` counters. `tools/server/server-context.cpp` clones the common sampler before speculative verification and restores it on a checkpoint rollback. Therefore the first read-only adapter needs distinct observations for backend transactional draws, common-sampler acceptance/residual draws, clone/copy and rollback boundaries.

   The counters and RNG fields are private implementation details; no stable public observer API was established in this source review. A first adapter should add a compile-time test/diagnostic observer or narrowly scoped internal hook that emits metadata/counter snapshots only and provably does not consume draws, change call order, or affect sampler results. Pin this commit and qualify that observer against a no-observer control. Do not log raw production random words.

   - https://github.com/ggml-org/llama.cpp/tree/db1abdd89d154a3cdd3261c233529c86267b123e
   - https://github.com/ggml-org/llama.cpp/blob/db1abdd89d154a3cdd3261c233529c86267b123e/src/llama-sampler.cpp
   - https://github.com/ggml-org/llama.cpp/blob/db1abdd89d154a3cdd3261c233529c86267b123e/common/sampling.cpp
   - https://github.com/ggml-org/llama.cpp/blob/db1abdd89d154a3cdd3261c233529c86267b123e/tools/server/server-context.cpp

3. **vLLM speculative decoding.** Current documentation distinguishes standard rejection sampling, whose intended target-distribution guarantee is subject to numerical precision, from FLy, which deliberately relaxes verification and is not distribution-preserving. SIILC must bind claims to the exact algorithm selected.  
   - https://docs.vllm.ai/en/latest/features/speculative_decoding/

4. **NIST SP 800-90 series.** Entropy-source and DRBG construction remain the standards foundation. SIILC does not replace entropy assessment or cryptographic validation.  
   - https://csrc.nist.gov/projects/random-bit-generation/publications

5. **OpenTelemetry GenAI semantic conventions.** Input/output content can be sensitive. Ordinary trace attributes must not become a side channel for prompts, raw seeds, random words or other protected stochastic state.  
   - https://opentelemetry.io/docs/specs/semconv/registry/attributes/gen-ai/

## 3. Reference implementation boundary

The first Rust implementation is isolated at `crates/tools/siilc-reference/`. It is intentionally outside Symtropy's physics-core crate and has no external runtime or cryptographic dependencies.

It provides a testable contract model for:

- bounded typed identifiers and event scopes;
- closed operation/purpose pairings;
- semantic event addresses;
- capability-like pre-consumption event/draw reservations;
- per-principal and per-generation event/draw quotas in one in-memory broker;
- separate generated and committed draw counters;
- lifecycle states: reserved, derived, proposed, verified, rejected and committed;
- exactly-once output identity in the reference ledger;
- a one-shot output-release gate that checks the actual payload against the digest committed by the event and delegates receipt authentication to an injected verifier;
- coupling-plan references containing only an identifier and digest, accepted only when an external authority pre-approves that exact reference for the event scope;
- algorithm metadata that prevents relaxed or unknown algorithms from claiming exact target-marginal preservation.

### Explicit limitations

The reference broker, ledger and release gate are in-memory only. They do not survive process restart, coordinate multiple hosts, authenticate callers, protect against malicious code in the same process, or establish production authorization.

The draw-source and receipt-verifier traits are interfaces. The crate contains no PRNG, DRBG, QRNG, entropy assessment, hash, signature or COSE implementation. Test verifiers are not cryptographic.

An event address gives an operation a stable identity; it does not imply that different models, logits, kernels or samplers will emit the same token.

The generated/committed counter interface explicitly avoids assuming one RNG draw corresponds to one emitted or committed token. Each engine adapter must qualify its own mapping.

## 4. Architecture and responsibilities

- **Symtropy:** deterministic reference experiments, numerical/probability-law oracles, adapter conformance and reproducible campaign evidence.
- **Mycelix:** future authority identity, policy grants, revocation and evidence custody. Integration follows only after the contract and independent verifier stabilize.
- **Symthaea:** a later system under test for semantic trajectory sensitivity; it must not certify its own stochastic authority or results.

The stochastic reference contract is not added to Symtropy's physics simulation core. Physics replay and inference stochastic-event assurance are related but distinct domains. Existing replay/checkpoint qualification remains owned by issue #8075.

## 5. Qualification model

Report each dimension separately. Do not create a compensatory aggregate score.

| Dimension | Required evidence |
|---|---|
| Event contract | All allowed operation/purpose combinations accepted; all undeclared pairs rejected |
| Authorization-before-consumption | A committed reservation exists before the source callback can execute |
| Quotas | Event and draw budgets enforced at principal and generation scopes; policy rotation does not reset use |
| Counter semantics | Generated and committed counts are separately observed; regressions and epoch changes are explicit |
| Lifecycle | Invalid transitions, duplicate output commitments and release-before-verify are rejected |
| Probability law | Distribution-preservation claims tested against an independent oracle for the exact algorithm/profile |
| Coupling | Shared variates only under an independently approved coupling plan; domain separation where required |
| Noninterference | Perturbing request A does not create unauthorized state or output influence on request B |
| Information flow | No raw seed/draw or sensitive content in ordinary telemetry; leakage is measured under explicit observer assumptions |
| Output visibility | Only the exact committed and verified payload may cross the output boundary |
| Performance | p50/p95/p99 latency, throughput, memory and failure rate under matched workloads |
| Evidence | Pinned engine, commit, build, hardware, algorithm, configuration, raw results and independent verifier |

## 6. Initial benchmark targets

These are proposed acceptance targets, not measured results:

- 100% of declared invalid operation/purpose and lifecycle fixtures rejected.
- Zero unauthorized accepted draws in the declared negative-control suite.
- Zero release of uncommitted, unverifiable or mismatched output.
- Zero quota overrun in deterministic concurrent-authority tests.
- Zero raw random words or production seeds in ordinary telemetry.
- Exact target-law qualification only for algorithms whose mathematical contract claims it; report statistical uncertainty and numeric tolerance.
- Initial p95 added-overhead objective of no more than 5%, measured only after the integrity gates pass.
- At least two pinned inference-engine adapters before any cross-engine assurance claim.

Use confidence intervals and disclose sample sizes. A zero-failure finite test suite is not proof of zero risk. Do not convert a skipped, unsupported or unavailable test into a pass.

## 7. Immediate engine experiment

The first adapter target is the pinned llama.cpp sampler source identified above.

The read-only adapter should:

1. Pin the exact upstream commit and build configuration.
2. Identify the sampler path and whether backend transactional mode is enabled.
3. Observe the RNG-generated and committed counters separately.
4. Observe accept/reject, reset, clone/copy and backend-begin boundaries.
5. Observe the separate `common_sampler` RNG operations used by standard rejection sampling: target selection, acceptance uniform, residual sampling and fallback sampling. Do not infer these from the backend `llama_sampler_dist` counters.
6. Observe speculative sampler clone/copy and checkpoint rollback, including the restored state boundary.
7. Add only a read-only diagnostic observer for private counters; compare observer-enabled and observer-disabled runs to prove no draw consumption, ordering or output changes.
8. Record only metadata and digests in normal telemetry; never log raw production random words.
9. Test fixed logits and deterministic fixture variates separately from production RNG.
10. Vary candidate count, rejection count, rollback, clone/copy and backend mode.
11. Verify that the adapter's token/draw mapping is declared rather than assumed.

Only after that should a vLLM challenger be added. Standard rejection sampling and relaxed methods such as FLy must be separate profiles, not averaged together.

## 8. CI and release discipline

The isolated reference crate has a dedicated workflow for formatting, locked tests, strict Clippy and a machine-readable smoke example using the repository's pinned Rust toolchain.

A CI result is a pass only when the exact branch/head completed the relevant check successfully. Queued, skipped, cancelled or absent checks remain pending.

No production security, cryptographic, physical influence, cross-platform determinism or inference-performance claim follows from the reference crate passing unit tests.
