# CFI-Space solver-certificate boundary v0.1

**Status:** research specification; no solver is integrated or independently reproduced by this document.  
**Date:** 2026-12-20  
**Owners:** #8016, #8305, #8306, #7944, #8004

## 1. Purpose

CFI-Space compares strong pose solvers without confusing three different claims:

1. **Objective optimality:** a candidate minimizes a specified objective over a precisely declared domain, to a stated optimality gap or exact certificate.
2. **Measurement-compatible set completeness:** every state satisfying a separate measurement-compatibility predicate in a declared physical domain is represented or conservatively excluded.
3. **Operational safety:** every material navigation-state branch supports the proposed action over the full required interval under qualified dynamics, disturbances, frames, timing and control constraints.

These claims compose, but no one of them implies the next.

A global MLE solver returns a minimizer of its objective. A branch-cover evaluator must still discover or conservatively cover all poses satisfying the declared compatibility threshold. A downstream state-tube verifier must still assess every material branch. The solver must never certify itself as its own completeness oracle.

## 2. Scope and ownership

| Work | Owns | Does not own |
|---|---|---|
| [#8016](https://github.com/Luminous-Dynamics/symtropy/issues/8016) | Exact P3P-root lane; bounded noisy pose-set cover; cell exclusion/coverage; complete/incomplete status | Solver-specific certificate interpretation |
| [#8305](https://github.com/Luminous-Dynamics/symtropy/issues/8305) | PnP* theorem assumptions, adapter status, independent objective/certificate audit, licensing gate | Branch completeness or tournament ownership |
| [#8306](https://github.com/Luminous-Dynamics/symtropy/issues/8306) | BnB-PnP node-state, finite-domain, backend-failure and termination audit | Pose-set completeness |
| [#7944](https://github.com/Luminous-Dynamics/symtropy/issues/7944) | Matched estimator/solver tournament and hardware Pareto frontier | Mathematical meaning of a solver's certificate |
| [#8004](https://github.com/Luminous-Dynamics/symtropy/issues/8004) | Branch-conditioned relative-state tubes and downstream orbital safety handoff | Pose solver or orbit propagator implementation |

The additional work items are children of the current programme. Do not create another general pose leaderboard, conformal scorecard, runtime-admission evaluator or safety verifier.

## 3. Upstream solver audit

### 3.1 PnP* global SDP MLE

Research reference: Chen, Eaton and Rosen, *PnP*: A Certifiable Solver for Perspective-n-Point*, arXiv:2610.31797 (22 October 2026): https://arxiv.org/abs/2610.31797

Reference implementation: https://github.com/doggydoggy0101/pnp-star  
Audited source revision: `112ab62cbd0985586fba84c94f140c8642425f1b`  
API documentation: https://github.com/doggydoggy0101/pnp-star/blob/112ab62cbd0985586fba84c94f140c8642425f1b/docs/rust.md

The current upstream Rust API exposes:
- `GlobalSolverResult.certified`;
- relaxation `rank` and `eigval_ratio`;
- `sdp_value`, `qcqp_value`, absolute and relative optimality gaps;
- `pose_recovered`;
- runtime.

The source documents the certificate condition as rank one plus nonzero dehomogenization depth for all observations. The implementation applies LM refinement when the relaxation is not certified and refinement is enabled. The refined pose is a useful candidate, but it does not inherit the global certificate.

The paper's result is for a known-correspondence pinhole MLE with known invertible intrinsics and iid isotropic Gaussian image noise. Its exactness result has explicit correspondence-count and non-critical camera-resectioning conditions and is local to a neighbourhood of noiseless measurements. For fewer than six correspondences, multiple MLE solutions can make the relaxation non-exact. These are applicability conditions, not incidental metadata.

**Adapter rule:** report a verified global-MLE certificate only when all applicable mathematical and implementation preconditions are independently checked. Otherwise report non-exact, out-of-scope, local-fallback or numerical failure. Preserve every result as candidate evidence, never as proof that other measurement-compatible poses do not exist.

### 3.2 Upstream BnB-PnP MLE

The same repository exposes `BnbSolver`, which reports:
- best objective (upper bound);
- lower bound and absolute/relative gap;
- node count;
- convergence flag;
- runtime.

The implementation is separate from the PnP* SDP path and must have a separate receipt and benchmark row.

The current implementation documents a minimum reference-point depth bound. The default is one world unit, and the source explicitly says this is an assumption that excludes optima with a closer reference point. The source searches two signed-depth charts and uses a derived reference reprojection bound. A result is therefore global only over the exact finite domain justified by those assumptions.

**Static audit hypothesis:** in the pinned upstream implementation, `solve_node` returns `None` for several distinct backend/API failures and non-OPTIMAL statuses. The outer search loop handles `Some` but has no explicit unresolved-node branch; it later marks an empty heap with a finite incumbent as chart exhaustion. A failed node may therefore be lost from the frontier and affect convergence. This has not been reproduced as a runtime defect; #8306 owns the injected-failure reproduction and upstream clarification.

**Adapter rule:** every node must be bounded/split, validly pruned, certified infeasible, proven out-of-domain, or retained as unresolved. Backend failure must never become infeasibility or convergence.

### 3.3 Other upstream paths

The upstream README/API also exposes:
- `LocalSolver`: EPnP initialization and LM refinement;
- `AlternativeSolver`: certifiable solver for alternative weighted reprojection / point-line errors, explicitly not the same MLE;
- `BnbSolver`: pinhole MLE branch-and-bound baseline.

Keep their objective semantics separate. Do not compare a robust consensus objective, an alternative weighted reprojection objective and Gaussian MLE as if they were the same quantity.

## 4. Typed solver disposition

The CFI adapter should emit one of:

| Disposition | Meaning | May seed #8016? | May exclude a #8016 cell? |
|---|---|---:|---:|
| `CERTIFIED_GLOBAL_MLE` | Independently verified global optimum under checked assumptions | Yes | No |
| `BOUNDED_OPTIMALITY_GAP` | Valid lower/upper bounds and declared gap | Yes | No |
| `LOCAL_FALLBACK_UNCERTIFIED` | Local refinement produced a candidate | Yes | No |
| `NON_EXACT_RELAXATION` | Relaxation did not meet exactness/certificate conditions | Yes, if pose is finite and validated | No |
| `OUT_OF_SCOPE` | Model/domain/noise/correspondence assumptions unsupported | Only as explicitly marked diagnostic | No |
| `INVALID_INPUT` | Invalid or mismatched inputs | No | No |
| `NUMERICAL_FAILURE` | Non-finite/overflow/solver failure without valid proof | No, unless separately validated as a mere seed | No |

The independent branch-cover evaluator has its own statuses:
- `COMPLETE`;
- `COMPLETE_WITH_MULTIPLE_COMPATIBLE_COMPONENTS`;
- `INCOMPLETE`;
- `OUT_OF_SCOPE`;
- `INVALID_INPUT`.

A solver result cannot upgrade the branch-cover status.

## 5. Evidence binding

Every solver receipt binds:
- solver name, version, source commit and build digest;
- exact world-point and image-observation identity;
- correspondence IDs and their provenance;
- target geometry/CAD revision and digest;
- intrinsic matrix, distortion declaration and calibration revision;
- camera/target frame conventions and units;
- measurement noise / covariance model and objective definition;
- theorem precondition results and reason codes;
- solver parameters, numerical backend and arithmetic mode;
- primal candidate and independently recomputed objective;
- lower/upper bounds, bound direction, gap and tolerance;
- relaxation rank/eigenvalue diagnostics or BnB node/frontier summary;
- fallback, failure and termination provenance;
- hardware, runtime, memory and energy measurement boundary;
- downstream #8016 cover receipt reference, without implying completeness.

Do not accept candidate-supplied declarations as evaluator truth. The evaluator owns hidden known-answer branches, compatibility, physical domain, and challenge labels.

## 6. Objective versus compatibility predicate

The MLE objective and the branch-cover compatibility predicate must be defined separately.

For a Gaussian known-correspondence model, an MLE objective may be expressed as a sum of whitened residual terms. A measurement-compatible set might instead be:

`F = { T in D : r(T)^T W r(T) <= tau }`

where `D`, `W`, and `tau` are declared independently.

Do not assume that a global minimizer proves all poses with objective value below a nonzero threshold have been found. Do not convert a probabilistic confidence region into a deterministic set-membership bound. If the compatibility predicate is derived from likelihood, declare the probability model, degrees of freedom, threshold derivation and distributional assumptions.

Heteroscedastic covariance, robust losses, outliers, lens distortion and unknown correspondences require separate validated formulations; they are not silently covered by an iid isotropic pinhole result.

## 7. Adversarial validation matrix

### PnP* SDP

- N = 3, 4, 5, 6, 8, 12 and larger;
- one to four P3P roots and nearly repeated roots;
- non-critical, near-critical and critical camera-resectioning geometry;
- rank-one versus higher-rank relaxation;
- valid rank-one certificate versus local LM fallback;
- moderate-noise in-domain versus outside the stated exactness neighbourhood;
- isotropic versus anisotropic/heteroscedastic noise;
- outliers, identity swaps and mismatched correspondences;
- distortion, intrinsic mismatch and stale calibration;
- positive-depth/cheirality boundaries;
- poor conditioning, non-finite values and timeout.

### BnB-PnP

- both signed-depth charts;
- valid and invalid min-depth assumptions;
- derived and deliberately narrowed gamma bounds;
- solver failure at root and after an incumbent exists;
- non-OPTIMAL backend status;
- failure during variable/task setup or solution/objective extraction;
- one chart failing while the other returns an incumbent;
- node-budget exhaustion;
- valid lower-bound pruning and independently certified infeasibility;
- degenerate depth cells distinct from generic backend failure;
- zero/near-zero objective and absolute-gap behavior;
- NaN/Inf/overflow and deterministic replay.

### Branch-cover boundary

For every solver candidate, challenge #8016 with:
- exact minimal-solver multiple-root cases;
- noisy pose sets with multiple disconnected components;
- cells near the compatibility threshold;
- unresolved interval cells;
- incomplete translation domain;
- SO(3) chart/cover boundaries;
- solver timeout/fallback;
- objective optimum known while multiple near-optimal physical branches remain.

**Required invariant:** no upstream solver status, lower bound or local candidate may directly classify a branch-cover cell as excluded or covered.

## 8. Matched comparison protocol

#7944 is the sole tournament owner. Use matched inputs, correspondences, calibration, objective, stopping criteria, hardware and budget wherever the methods permit.

Solver arms:
1. PnP* global SDP MLE;
2. PnP-star BnB MLE;
3. SQPnP / EPnP;
4. exact P3P/AP3P roots;
5. robust BnB-PnP under its declared consensus/outlier model;
6. DOPER known-CAD learned keypoints + robust PnP / heatmap refinement;
7. UE-Pose RGB/event candidate generation where data and implementation access permit;
8. independent CFI interval/root-isolation branch-cover evaluator.

Report separately:
- objective and objective compatibility;
- theorem/domain applicability rate;
- certificate success and failure rate;
- relaxation rank, fallback and timeout rate;
- optimality gap and bound quality;
- branch recall, false exclusions and complete/incomplete rate;
- silent misses / false-safe acceptance;
- selective risk versus coverage;
- p50/p95/p99 end-to-end latency, energy, memory and throughput;
- resource-bound failures.

Do not compare raw paper timing across GB300, Orin NX, Orin Nano or other different hardware. Measure acquisition/decode/crop/transfers/inference/solver/gating/receipt on the same board. Separate model-only timing from full pipeline timing.

Keep the task lanes distinct:
- known-target monocular pose (SPEED+);
- paired lighting intervention (ECLIPSE);
- unseen-target/multi-target generalization (SpaceSense-Bench);
- operational relative navigation (StarFOX-type);
- multi-sensor proximity inspection (R5-S10-type);
- independent evidence qualification (CFI-Space).

A system-level mission demo is not a pose-estimation leaderboard score. A pose score is not an operational navigation guarantee.

## 9. Licensing and deployment boundary

The reference `pnp-star` repository declares MIT licensing. Its README requires a MOSEK license (free for academic use), and the Rust workspace depends on MOSEK 11.2 with dynamic linking and runtime library-path requirements.

Before code reuse, vendoring, linking or making it a default dependency:
- inspect all transitive license and notice obligations;
- confirm commercial and distribution compatibility of MOSEK terms for intended deployments;
- confirm supported toolchain/platform/runtime requirements;
- isolate the solver behind an optional adapter/feature;
- provide deterministic no-MOSEK receipt-fixture tests;
- do not copy upstream implementation until license and attribution review completes.

MIT licensing of the wrapper repository alone does not establish that the complete dependency chain is freely redistributable.

## 10. Benchmark targets and promotion gates

All are proposed, not achieved:

- zero false global-certificate claims on frozen negative controls;
- 100% independent objective/bound-direction parity on exact fixtures;
- zero unresolved BnB nodes omitted from final receipts;
- search-budget exhaustion always returns INCOMPLETE;
- zero solver-produced cell exclusions in #8016;
- 100% branch recall on bounded known-answer cases;
- zero false-safe acceptance on frozen deterministic adversarial controls;
- coverage at 50/80/90/95/99% with independent target/session/trajectory intervals;
- report statistically bounded silent-miss rate on HIL; never infer real-world zero risk from finite tests;
- complete Pareto frontier across integrity, pose quality, availability, latency, energy and memory.

Do not use a weighted aggregate that allows a strong mean rotation score to compensate for a false certificate, silent miss, unsafe branch omission or resource-bound violation. Integrity gates are non-compensatory.

## 11. Execution sequence

1. Complete #8305 paper-to-code/precondition and API receipt audit.
2. Reproduce or refute the #8306 BnB failure-path hypothesis using injected backend statuses.
3. Build mock/fixture solver receipts so CI does not require MOSEK.
4. Add solver adapters only after source/license/runtime review.
5. Feed candidate poses into #8016 without changing cover ownership.
6. Connect qualified branch-cover receipts to #8004.
7. Run matched tournament work under #7944.
8. Add HIL/physical datasets only with explicit rights, independent labels and frozen holdout governance.

## 12. Claim ceiling

A passing solver-adapter test means the adapter correctly interprets solver outputs under its declared assumptions. It does not prove correct feature correspondences, physical camera calibration, target geometry validity, statistical calibration, complete measurement-compatible set coverage, relative velocity, orbital state validity, HIL/flight performance, or maneuver safety.

The defensible product is not “a pose with a confidence number.” It is a chain of separately qualified claims whose assumptions, domains, unresolved cases and failure paths remain visible and independently replayable.
