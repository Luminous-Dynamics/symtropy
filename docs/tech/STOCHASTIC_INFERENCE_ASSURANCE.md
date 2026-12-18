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

2. **TensorRT-LLM sampler.** Current documentation describes per-request random streams and also notes that selected sampling kernels can vary with batch shape. Its standard and block speculative rejection-sampling modes are described as lossless, while relaxed-acceptance configurations are distinct. This makes batch-size, scheduling and configuration perturbations important adapter tests; it also shows why an event-address contract cannot itself promise identical tokens across kernels.
   - https://nvidia.github.io/TensorRT-LLM/latest/features/sampling.html
   - https://nvidia.github.io/TensorRT-LLM/advanced/speculative-decoding.html

3. **llama.cpp transactional backend sampling.** Re-inspected at upstream `master` commit `db1abdd89d154a3cdd3261c233529c86267b123e` (2026-12-16). The exact source blobs inspected were:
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

4. **vLLM speculative decoding.** Current documentation states that standard rejection sampling is theoretically lossless up to numerical precision and describes implementation validation through rejection-sampler convergence and greedy-sampling equality. FLy deliberately relaxes verification and is not distribution-preserving. SIILC must bind claims to the exact algorithm selected.  
   - https://docs.vllm.ai/en/latest/features/speculative_decoding/  
   - https://docs.vllm.ai/en/latest/features/speculative_decoding/fly/

5. **NIST SP 800-90 series.** Entropy-source and DRBG construction remain the standards foundation. SIILC does not replace entropy assessment or cryptographic validation.  
   - https://csrc.nist.gov/projects/random-bit-generation/publications

6. **OpenTelemetry GenAI semantic conventions.** Input/output content can be sensitive. Ordinary trace attributes must not become a side channel for prompts, raw seeds, random words or other protected stochastic state.  
   - https://opentelemetry.io/docs/specs/semconv/registry/attributes/gen-ai/

## 2A. Industry baseline and differentiation

Snapshot checked **2026-12-16**. This is a capability comparison, not a claim that the engines have been exhaustively benchmarked against one another.

| System | Existing strength | SIILC gap it does not itself close |
|---|---|---|
| JAX PRNG | Threefry counter-based generation and functional key splitting provide a mature basis for parallel, reproducible random streams. | No inference-specific grant, sampler lifecycle, output commitment or engine adapter assurance is implied by the PRNG design. |
| llama.cpp | Backend multi-output sampling has a temporary RNG stream and separate generated/committed counters. Standard speculative verification also uses a separate common-sampler RNG for acceptance and residual draws; sampler state is cloned and restored on relevant checkpoint rollback. | These are private implementation details; a read-only observer must qualify every stream and rollback boundary without changing draw order. A single counter pair cannot represent all stochastic operations in the full path. |
| vLLM | Standard rejection sampling is documented as lossless up to numerical precision, with rejection-sampler convergence and greedy-equality validation. Its FLy verifier is explicitly lossy and does not preserve the target distribution. | Guarantees are algorithm/profile-specific; a claimed exact result must never be inherited by an approximate verifier or unknown sampler profile. |
| TensorRT-LLM | Documents per-request RNG streams whose draws depend on request seed, prompt length and draws so far rather than batch position; fused sampling and standard/block speculative rejection paths are available. | The docs also warn that outputs can differ across batch sizes because the selected kernel/algorithm may change. Batch-shape invariance is therefore an empirical property of a pinned configuration, not a universal assumption. |
| NIST SP 800-90 series | Provides established standards for DRBG mechanisms, entropy-source validation and RBG constructions; SP 800-90C is final. | These standards do not define inference semantic addresses, sampler operation authorization, speculation rollback or output-release evidence. |

The differentiator is therefore not "better randomness" in the abstract. SIILC aims to connect **semantic event identity → pre-consumption authority → declared algorithm/probability contract → observed engine state → output digest/receipt → independent release decision**. Each link must be independently qualified. Where the engine cannot expose a stable observation, the result must be marked unsupported or limited; the adapter must not silently reconstruct certainty from incomplete counters.

## 3. Reference implementation boundary

The first Rust implementation is isolated at `crates/tools/siilc-reference/`. It is intentionally outside Symtropy's physics-core crate and has no external runtime or cryptographic dependencies.

It provides a testable contract model for:

- bounded typed identifiers and event scopes;
- closed operation/purpose pairings;
- semantic event addresses containing an explicit sampler process epoch as well as tenant/request/generation/policy/logical-step/operation/purpose/draw-slot;
- broker-issued, non-cloneable sampler permits bound to the event's process epoch, with event/draw capacity reserved before source entry;
- per-principal and per-generation event/draw quotas in one in-memory broker;
- separate generated and committed draw counters;
- lifecycle states: reserved, derived, proposed, verified, rejected and committed;
- exactly-once output identity in the reference ledger;
- a one-shot output-release gate that checks the actual payload against the digest committed by the event and delegates receipt authentication to an injected verifier;
- coupling-plan references containing only an identifier and digest, accepted only when an external authority pre-approves that exact reference for the event scope;
- algorithm metadata that prevents relaxed or unknown algorithms from claiming exact target-marginal preservation.

### Explicit limitations

The reference broker, ledger and release gate are in-memory only. They do not survive process restart, coordinate multiple hosts, authenticate callers, protect against malicious code in the same process, or establish production authorization.

The draw-source, payload-digest and receipt-verifier traits are interfaces. The crate contains no PRNG, DRBG, QRNG, entropy assessment, hash, signature or COSE implementation. The release gate requires one composite verifier object to provide both payload digesting and receipt verification, then compares the recomputed payload digest with the digest bound at commitment. Test digests/verifiers are intentionally non-cryptographic.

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

- **Semantic contract:** 100% of declared valid operation/purpose combinations accepted and all undeclared combinations rejected; every event identity includes an explicit process epoch.
- **Authorization-before-consumption:** zero source-callback invocations for unauthorized, expired, wrong-scope or over-budget requests. Assert this with an independent callback counter, not only a returned error.
- **Quota isolation:** zero event/draw overrun across principal and generation limits; test policy rotation, authority-epoch rollover, concurrent requests, integer overflow and source failure after reservation.
- **Counters:** zero accepted snapshots with committed draws greater than generated draws, counter regression within an epoch, or a process epoch inconsistent with the event address. Generated draws and committed draws remain separate; token mapping stays unqualified until the adapter proves it.
- **Lifecycle/output:** zero skipped transitions, duplicate output commitments, release-before-verification, digest mismatch, receipt mismatch or repeated release.
- **Probability law:** for each algorithm claiming exact target-marginal preservation, use independent fixed-logit oracles over vocabulary sizes 2, 3, 17, 257 and selected full-vocabulary cases. Include ties, near-zero probabilities, top-k/top-p/grammar masks, temperature transforms, draft-distribution support edge cases, acceptance and residual branches. Report total-variation distance, maximum absolute probability error, confidence intervals, sample counts and multiplicity correction. Derive sample size from a predeclared detectable deviation and power target; do not set a pass threshold after seeing results.
- **Coupling:** demonstrate that shared uniforms are used only under an exact pre-approved plan identifier/digest; negative controls with an unapproved digest must fail before draw-source entry. For independent domains, test for unintended correlations and cross-event stream reuse.
- **Noninterference:** perturb, cancel, reorder and batch request A while holding request B's address and inputs fixed. Require B's addressed draw sequence and state to remain unchanged under the declared engine/adapter profile; report any engine-specific limits rather than claiming universal identity.
- **Information flow:** zero raw random words, production seeds, key material or protected prompt/output content in ordinary telemetry. Add explicit canary tests and state the observer/threat model.
- **Performance:** initial objective is p95 added overhead <=5% and throughput regression <=2% versus the identical engine build with the observer disabled; measure CPU and GPU paths separately at batch sizes 1, 4, 16 and 64 under low/medium/high load. Report p50/p95/p99 latency, tokens/s, memory, CPU/GPU utilization, observer event rate, and dropped/late evidence. These are proposed engineering targets, not results.
- **Engine coverage:** at least two pinned, independently instrumented engines before any cross-engine assurance claim. One llama.cpp adapter is not enough.

Use confidence intervals and disclose sample sizes. A zero-failure finite test suite is not proof of zero risk. For categorical output laws use a goodness-of-fit test plus effect-size bounds; do not interpret a non-significant p-value as proof of exactness. Correct for multiple tested distributions and retain held-out fixtures. Do not convert a skipped, unsupported or unavailable test into a pass.

## 7. Immediate engine experiment

The first adapter target is the pinned llama.cpp sampler source identified above.

The read-only adapter should:

1. Pin the exact upstream commit and build configuration.
2. Bind the SIILC event process epoch to the sampler instance/process lifetime; a restart must start a new epoch and invalidate cross-epoch deltas.
3. Identify the sampler path and whether backend transactional mode is enabled.
3. Observe the RNG-generated and committed counters separately.
4. Observe accept/reject, reset, clone/copy and backend-begin boundaries.
5. Observe the separate `common_sampler` RNG operations used by standard rejection sampling: target selection, acceptance uniform, residual sampling and fallback sampling. Do not infer these from the backend `llama_sampler_dist` counters.
6. Observe speculative sampler clone/copy and checkpoint rollback, including the restored state boundary.
8. Add only a read-only diagnostic observer for private counters; compare observer-enabled and observer-disabled runs to prove no draw consumption, ordering or output changes.
9. Record only metadata and digests in normal telemetry; never log raw production random words.
10. Test fixed logits and deterministic fixture variates separately from production RNG.
11. Vary candidate count, rejection count, rollback, clone/copy, batch size, worker count and backend mode.
12. Verify that the adapter's token/draw mapping is declared rather than assumed.
13. Run request-interleaving and schedule-permutation tests to determine whether a semantic event address can be mapped to a stream independent of batch/order on this engine; report a negative result as a real limitation, not a hidden normalization.

Only after that should a vLLM challenger be added. Standard rejection sampling and relaxed methods such as FLy must be separate profiles, not averaged together.

## 8. CI and release discipline

The isolated reference crate has a dedicated workflow for formatting, locked tests, strict Clippy and a machine-readable smoke example using the repository's pinned Rust toolchain.

A CI result is a pass only when the exact branch/head completed the relevant check successfully. Queued, skipped, cancelled or absent checks remain pending.

No production security, cryptographic, physical influence, cross-platform determinism or inference-performance claim follows from the reference crate passing unit tests.
