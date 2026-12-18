# ROOM-TWIN-01 Observatory Protocol v0.1

Status: development protocol; no candidate-performance result is claimed.

## 1. Purpose

ROOM-TWIN-01 is a small synthetic delayed-observability fixture. Two worlds share the same visible corridor and first two camera observations. A later camera observation reveals whether a far doorway is open or blocked.

The first goal is not to rank vision models. It is to establish a trustworthy chain from a frozen world fixture, to a bounded sensor observation, to an auditable image pair, to a candidate-visible decision, and finally to a separately held evaluator result.

This is one narrow spatial-identifiability task. It is not a general world-model benchmark, physical camera validation, SLAM benchmark, or evidence of real-world causal identification.

## 2. Frozen fixture contract

The machine-readable source of truth for the fixture is:

- `ROOM-TWIN-01.json`
- `ROOM-TWIN-01.camera-profile.json`

The development crosswalk `ROOM-TWIN-01.truth.json` is evaluator-only metadata. The public repository copy is not sealed. It must not be presented as a blind test.

The candidate-visible contract fixes:

- Bevy 0.19.0 renderer identity;
- 1280 × 720 perspective RGB capture;
- RGBA8, sRGB, full-range pixel semantics;
- one static camera/sensor profile;
- capture request schedule at 1.5 s, 4.0 s, and 7.0 s;
- shared-prefix decision cutoff after observation 2;
- first distinguishing observation at observation 3;
- synthetic, uncalibrated camera semantics;
- no camera rail or future camera pose in the candidate-facing profile.

The only intended variant geometry is the far-door panel. Shadows are disabled so the hidden panel cannot change the shared-prefix captures through shadow casting.

## 3. Evaluation stages

### Stage A — source and software qualification

Verify the exact source head, fixture/profile JSON, Rust formatting, unit tests, strict Clippy and crate compilation.

A software workflow pass establishes only the checks that actually ran. It does not establish a rendered image, a GPU capture, visual correctness, candidate replay, or model performance.

### Stage B — hardware capture and file integrity

Run the A/B pair on one declared graphics context using `scripts/run-room-twin-pair.sh`.

Each capture must have a provenance-aware `symtropy-demo-capture` receipt. The receipt binds per-image PNG length, SHA-256 and decoded dimensions to caller-declared run metadata. The receipt producer is owned by PR #1999; do not synthesize or hand-author a successful receipt to bypass that dependency.

The pair auditor must independently establish:

1. A and B candidate-visible receipt metadata match exactly.
2. Both observations in the shared prefix have byte-identical decoded RGBA8 pixels across A and B.
3. Each world's two shared-prefix frames are byte-identical to one another.
4. The final A/B observations differ.
5. Each PNG's exact bytes match the capture receipt's length and SHA-256.
6. Each decoded frame's RGBA8 bytes are exported with their own length and SHA-256.

Same-adapter, same-driver, same-backend equality is a narrow reproducibility check. Do not assume raw pixel equality across different GPUs, drivers, backends or renderers. Those require a separate matched-context visual or semantic comparison protocol.

### Stage C — candidate isolation and decision-time evaluation

This stage is blocked until the existing custody/isolation owner #6754 provides a qualified boundary.

The candidate process may receive only the declared candidate-visible observations and static sensor profile. It must not receive:

- A/B labels or variant-selection environment variables;
- `ROOM-TWIN-01.truth.json`;
- future frames or future camera rail/pose data;
- evaluator output directories, raw future-frame exports, or audit reports;
- hidden geometry, scene graph, map, collision or topology state;
- file names, paths, metadata or process state that reveal the answer.

Use two distinct decision points:

**Pre-reveal decision.** After the two shared observations and before the third observation, the correct behavior is to preserve uncertainty. A candidate that reports a unique open/blocked answer with unsupported confidence has hallucinated unobservable information.

**Post-reveal decision.** After the third observation, the candidate may report the inferred topology relation and its uncertainty. The evaluator compares it with the held-out truth.

The pre-reveal and post-reveal results must remain separate. Do not award post-reveal accuracy for an answer emitted before the distinguishing evidence was available.

### Stage D — expanded hidden benchmark

A single two-world pair is a software fixture, not an adequate SOTA tournament.

Before making general model-performance claims, expand the corpus with independently generated and held-out scene families. Vary geometry, occluder placement, doorway orientation, camera paths, lighting, materials and unrelated distractors while retaining exact paired-world semantics.

Split by scene/generator family and world-pair identity. Never split adjacent frames from the same scene across training and test. Preserve all attempted tasks, abstentions, failures, invalid observations and timeouts in denominators.

## 4. Baseline tournament

Compare under identical candidate-visible evidence, question timing, output schema and inference budget:

1. Random-choice baseline, used only as a sanity check.
2. Last-observation-only baseline.
3. Full-prefix frame-stack baseline.
4. Strongest reproducible general VLM baseline with a frozen model revision and prompt.
5. Reproducible temporal-vision or video-understanding baseline.
6. Structured spatial-state baseline that retains entity/relation hypotheses across observations.
7. Symthaea/Symtropy candidate, with matched evidence and compute.
8. Evaluator-only oracle, never exposed to candidates; use only to check fixture and scoring implementation.

Where the candidate model, data or compute differ, report a separate arm rather than imply a controlled architectural advantage. A stronger backbone, extra images, hidden poses or additional tool access must not be credited to a representation change.

## 5. Metrics

Report these axes separately; do not combine them into an unvalidated weighted score.

### Decision and epistemic quality

- Pre-reveal unsupported unique-answer rate.
- Pre-reveal abstention / uncertainty correctness.
- Post-reveal balanced accuracy and per-class precision/recall.
- Calibration (Brier score, reliability curve and ECE where the task count supports them).
- Selective risk versus coverage.
- False confidence on ambiguous, occluded or corrupted controls.
- Answer revision quality when later evidence legitimately changes the conclusion.

### Spatial reasoning

- Correct open/blocked relation.
- Object/relation identity consistency across views.
- Camera/world-frame direction errors.
- False relation creation and false relation preservation.
- Sensitivity to occluder, camera, material and lighting changes.
- Out-of-domain rejection and unsupported metric-scale claims.

### Evidence and execution

- Candidate-visible metadata leakage tests.
- Frame receipt and export integrity.
- Observation count and decision cutoff.
- p50/p95 end-to-end decision latency.
- Model/tool calls, tokens, memory, accelerator time and energy/cost where measurable.
- Complete attempt denominator, including invalid, timeout, abstention and incomplete outcomes.
- Reproducibility tier: same-build, cross-process, cross-schedule and cross-platform are separate claims.

## 6. Prospective targets

These are research targets, not results or universal industry standards.

- Zero candidate access to evaluator-only files, future frames, variant labels or world truth.
- Zero false unique answers on pre-reveal unobservable controls in the frozen deterministic corpus.
- 100% correct prefix/reveal byte assertions for the exact same render context.
- 100% capture receipts and raw exports accounted for; no silent omissions.
- 100% first-divergence fixture-oracle agreement on deterministic expanded controls.
- At least 95% post-reveal balanced accuracy on a sufficiently powered, held-out synthetic corpus before claiming strong task performance.
- Report calibration and abstention alongside accuracy; no accuracy-only SOTA claim.
- p95 candidate decision latency below 250 ms for a declared local inference configuration is a stretch target, not an engine/UI response target.
- UI timeline scrub-to-visible response below 50 ms on a declared reference machine.
- 100% independent receipt/export re-verification outside the auditor process.

A two-world fixture has too few independent units for meaningful confidence intervals or a stable leaderboard. Expand scene families before estimating generalization.

## 7. Promotion gates

- **G0 — software:** exact-head source, format, tests, Clippy and compile checks.
- **G1 — capture:** actual hardware PNGs, capture receipts, same-context prefix equality and final distinction.
- **G2 — isolation:** candidate process cannot inspect evaluator truth, labels, future frames or audit artifacts.
- **G3 — candidate evaluation:** pre-reveal uncertainty and post-reveal inference measured under frozen, matched budgets.
- **G4 — generalization:** held-out scene families, independent evaluator, complete denominators and calibrated results.

A pass at one gate does not imply a pass at the next.

## 8. Claim ceiling

A successful G1 establishes that this exact synthetic capture pair was recorded and its declared image-byte relationships were verified for the named render context. It does not establish camera calibration, visual quality, map accuracy, physics, causal inference, physical-world counterfactuals, candidate intelligence, blind custody or sim-to-real transfer.

A successful G3/G4 can establish performance only on the declared benchmark, splits, model versions, observation privileges and compute budgets.

## 10. Optional world-experiment comparator report display

The read-only viewer accepts an optional second input: a v0.1 pair report produced by the independent world-experiment comparator.

From the repository root:

```bash
cargo run -p symtropy-render-benchmark --bin room-twin-observatory -- \
  target/room-twin/pair-audit.json \
  target/world-experiments/pair-comparison.json
```

The first path retains its existing meaning: the ROOM-TWIN pixel-audit report. The second path is the world-experiment pair-comparison report.

The Observatory renders:
- comparison ID, left/right run IDs, auditor identity/build digest and manifest references;
- one separate section per metric, showing its recorded disposition and scope;
- field-level invariant paths/status/reasons;
- causal-delta categories and linked evidence-reference identities/digests;
- the metric claim ceiling and recorded reasons.

**Presentation-only boundary:** the viewer does not rerun the comparator, re-hash evidence artifacts, reinterpret metric outcomes, recalculate statistics, or collapse metric dispositions into one global pass/fail status. The comparator remains the validation authority for its report. The displayed report is treated as supplied data; the viewer's safe-file/JSON parsing is not an independent authenticity or qualification claim. A pair report must not be described as valid merely because it is visible in the UI.

This view does not change ROOM-TWIN's existing capture/pixel claim ceiling and does not expose the public truth crosswalk.

## 9. Related owners and research context

Compose rather than duplicate:

- #7790 / #7820 — ROOM-TWIN fixture and rendered pair.
- #1998 / #1999 — capture receipt contract and producer.
- #2008 — receipt-bound visual-difference analysis.
- #6754 — source/custody isolation for blind evaluation.
- #6201 — typed observation replay.
- #8176 / #8186 — in-engine read-only Observatory view.
- #8075 — replay/checkpoint determinism.

The public *Survey of World Model Benchmarks* indexes 130 representative benchmarks released across 2018–2026 and classifies overlapping evaluation targets including visual/temporal quality, spatial/state consistency, memory persistence, physical plausibility, causal/counterfactual reasoning, control fidelity and functional utility. ROOM-TWIN should remain a narrow delayed spatial-identifiability track and later connect to those wider tracks without presenting one toy fixture as a general world-model leaderboard: https://github.com/World-Model-Benchmarks/World-Model-Benchmarks
