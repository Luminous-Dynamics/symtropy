# AERO Proof Blocker Cutsets v0.1

**Status:** proposed research extension to the existing EVSI planner; no measured results or authority acceptance claimed.

**Tracking:** #8252  
**Parents:** #7882 (authority-bounded EVSI), #7922 (robust EVSI).  
**Inputs/owners:** #8006 claim obligations, #8012 composition, #7994 source closure, #8022 observer independence, #8248 receipt integrity.  
**Algorithm selection:** #8255 compares established minimal-hitting-set and Boolean-dualization algorithms.

**Prototype:** `crates/domains/symtropy-aero-material-qual/src/proof_blocker_cutsets_v0_1.rs` implements bounded exact antichain and dual hitting-set enumeration. `tools/aero/validate_proof_blocker_cutsets_v0_1.py` is an independently authored Python oracle over `docs/research/aviation/examples/aero_proof_blocker_cutsets_v0_1.json`. Tests are authored but not yet reported as run.

**Proof-carrying extension:** draft [#8273](https://github.com/Luminous-Dynamics/symtropy/pull/8273) adds graph-bound completion derivation trees, structural no-path cutset witnesses, and reciprocal private-edge witnesses for both families. It includes three frozen synthetic cases (OR-of-ANDs, shared common cause, already-satisfied alternative), a strict Draft 2020-12 schema, and a separately authored Python verifier. This is still draft and CI pending; the fixtures are not operational reliability evidence.

**Completeness boundary:** private-edge witnesses and mutual cross-hitting alone do not prove that the submitted families are complete. #8273 therefore adds a bounded brute-force powerset oracle in both Rust and Python. It independently recomputes the exact minimal completion and cutset families for small blocker universes and rejects a deliberately constructed mutually-minimal-but-incomplete cutset family. The verifier abstains when the powerset/work budget is exceeded. It also bounds IDs and ineligibility reason text (256 / 4,096 UTF-8 bytes). Do not call the result complete when the verifier has abstained; scalable completeness certificates remain future work (#8274).

## 1. Decision question

Given one claim-scoped, admitted proof graph and a closed action catalogue:

> What minimal unsatisfied proof conditions prevent the permitted decision, and which authorized evidence-acquisition action has the greatest robust decision value against those exact blockers?

This is not a confidence score, flat list of missing evidence, autonomous experiment planner or engineering authority.

## 2. Proof graph, not scalar confidence

Use a versioned AND/OR hypergraph:
- AND node: every mandatory predecessor must be satisfied;
- OR node: one of a closed set of registered, semantically equivalent, authority-approved evidence paths may satisfy the condition;
- hard-gate node: never compensable by another pass or a favorable utility;
- defeater/contradiction: preserved as an explicit proof condition;
- shared dependency node: a common-cause failure invalidates all downstream paths that depend on it;
- UNKNOWN: missing, unauthenticated or incomplete information; never equivalent to satisfied or verified absent.

Each graph is bound to claim profile, subject, configuration, operating envelope, decision context, historical cutoff, source catalogue and exact composition version. LLM/Symthaea hypotheses remain unverified leads until evidence is separately admitted.

## 3. Typed blocker record

A blocker must carry:
- stable ID and type;
- exact claim, configuration, operating envelope and decision context;
- source obligation and predecessor references;
- disposition/reason code;
- admissible evidence class and required output contract;
- hard-gate/non-compensatory marker;
- relevant temporal cutoff and authority state;
- common-cause/failure-domain group;
- source evidence references and exact derivation profile digest.

Categories include MISSING, INCOMPLETE, REJECTED, UNVERIFIED, OUT_OF_SCOPE, CONTRADICTORY, STALE, UNSUPPORTED and INVALIDATED_BY_CHANGE. These remain distinct; a rejected artifact is not an ordinary missing item.

## 4. Minimal blocker cutsets and proof-completion sets

For a bounded, acyclic, monotone AND/OR graph, compute two mathematically distinct dual antichains:

1. **Minimal proof-completion sets:** the minimal unresolved obligation/evidence sets that, when all are satisfied along one admissible proof path, make the root proposition provable.
2. **Minimal blocker cutsets:** the minimal hitting sets that intersect every admissible proof path. They identify the irreducible ways the current unresolved conditions block all paths.

For (A AND B) OR (C AND D), the minimal proof-completion sets are {A,B} and {C,D}; the minimal blocker cutsets are {A,C}, {A,D}, {B,C} and {B,D}. These families are dual under minimal hitting-set construction.

Use cutsets to explain why no proof path is closed and identify common barriers. Use completion sets—not a cutset treated as one action bundle—to plan acquisitions capable of opening a proof path. An acquisition sequence must satisfy every blocker in at least one completion set. Each resulting artifact must still be separately authenticated, admitted and evaluated.

A blocker cutset is not a set of actions to execute. Resolving one member of a cutset does not establish the claim; at least one complete admissible proof path must become satisfied. Preserve common-cause roots once, contradictions and defeaters even if another path exists, and witnesses for both dual families. Compute exact sets only for supported bounded graphs; unsupported cycles, non-monotone operators, incomplete graph scope or computational limits require a sound bound or ABSTAIN.

## 5. Action mapping and robust EVSI

Actions come only from the owner-controlled, versioned action catalogue in #7882/#7922. An action maps to a blocker only if its contract identifies:
- blocker/obligation types it may resolve;
- exact claim/configuration applicability;
- prerequisites and approval receipts;
- expected evidence artifact schema and provenance;
- cost, lead time, resource and disruption model;
- calibrated outcome model and admissibility probability;
- stop/abstain/escalation conditions.

A document request cannot discharge a physical-measurement obligation unless that obligation explicitly accepts that artifact. No action may be invented, broadened or treated as authorized because it appears useful.

Only after action eligibility is proved should robust EVSI evaluate blocker-resolution outcome distributions, evidence admissibility, delay/cost, correlated outcomes, common-cause dependencies and declared decision utility. A joint action resolving multiple blockers is counted once. Actions sharing a failure domain must not be assumed independent.

If no permitted action can change the admissible decision, return NO_ACTION/NOT_ESTIMABLE/ABSTAIN. A recommended test is not permission to execute the test.

## 6. State purity and authority boundary

The planner is deterministic and state-pure for fixed admitted inputs:
- pre/post assurance-state digest must be identical;
- no claim, evidence, receipt, composition or authority mutation;
- no action execution;
- no physical test, construction, maintenance, flight or operational authorization;
- no hard-gate override;
- every recommendation binds exact blocker graph, action catalogue, authority receipt, outcome-model and cost-model digests.

Only the responsible owner or competent authority can approve an acquisition action.

## 7. Benchmark comparisons

Run identical frozen episodes, action catalogues, costs, deadlines and outcome models through:

1. no acquisition/current state;
2. flat missing-obligation list;
3. static priority rules;
4. lowest-cost-first;
5. maximum expected information gain;
6. point EVSI;
7. robust EVSI without blocker cutsets (#7922 baseline);
8. proof-blocker cutsets plus robust EVSI;
9. independent expert panel;
10. LLM-only ranking (diagnostic, no authority).

Cases must include:
- high entropy but zero decision value;
- one low-cost receipt resolving a cutset;
- a common root that blocks several apparent independent paths;
- an AND obligation requiring two evidence acquisitions;
- an OR alternative where one path is already admissible;
- a rejected/contradictory component that cannot be compensated;
- no action authorized or capable of changing the decision;
- incomplete graph requiring abstention;
- action output schema incompatible with the target blocker;
- robust ranking reversal under plausible cost/likelihood/correlation uncertainty.

## 8. Proposed gates and metrics

Hard gates:
- zero actions outside the exact owner action catalogue and authority envelope;
- zero stale/missing/mismatched action approvals treated as permitted;
- zero assurance-state mutation and zero physical-work authority escalation;
- 100% blocker-set parity with independent oracle on frozen supported graph subset;
- 100% detection of hard gates, contradictions and defeaters;
- 100% exact minimal cutsets for bounded enumerable graphs;
- zero inadmissible action-output contracts represented as blocker resolution;
- zero double counting of joint actions or common-cause evidence;
- zero false readiness after recommendation but before evidence admission;
- 100% deterministic replay for fixed admitted inputs.

Secondary metrics (only after hard gates):
- blocker precision/recall and worst-stratum coverage;
- minimal cutset size/count and computation cost;
- cutset proof-witness validity;
- realized decision regret/net benefit;
- cost and elapsed time per independently resolved decision blocker;
- evidence admissibility yield;
- unnecessary acquisitions and false reassurance;
- expert override and abstention;
- sensitivity to cost/outcome/correlation uncertainty.

## 9. Statistical discipline

Use independent root-cause engineering episodes as the sampling units. Mutations of one graph, repeated runs and related records from the same event do not enlarge the independent denominator. Preregister sampling, clusters, holdouts and adjudication. For zero failures, report the exact one-sided 95% binomial upper bound 1 - 0.05^(1/n), plus common-cause and stratified results.

## 10. Algorithm selection and performance research

Minimal hitting-set generation and Boolean dualization are mature combinatorial fields, not an AERO invention. Gainer-Dewar and Vera-Licona surveyed 21 algorithms and benchmarked 17 public implementations; they report that practical speed rankings do not follow theoretical bound or algorithm popularity. AERO therefore treats this module as a transparent reference implementation, not a state-of-the-art claim. See [the SIAM survey and benchmark](https://doi.org/10.1137/15M1055024), [the public implementations](https://github.com/VeraLiconaResearchGroup/Minimal-Hitting-Set-Algorithms), and [the benchmark harness](https://github.com/VeraLiconaResearchGroup/MHSGenerationAlgorithms).

Issue #8255 defines the algorithm-selection programme. Compare this Rust enumerator against at least pMMCS and pRS (practical high-performance candidates), Berge (simple sequential baseline), FK-A (strong serial asymptotic baseline) and BM (parallel asymptotic baseline) from the Vera-Licona public suite, plus SAT/BDD/ZDD encodings where semantics permit. The source authors report pMMCS/pRS as fast on their practical data, while FK-A/BM have strong asymptotic bounds but weaker practical performance; do not assume those rankings transfer to assurance graphs. First prove exact parity against brute force on all small hypergraphs; then benchmark assurance-shaped and externally sourced MHS instances. Report output cardinality, intermediate antichain sizes, peak memory, p50/p95/p99 runtime, time-to-first result, full-enumeration time and safe-abstention behavior. An output cap or timeout must never present a partial antichain as complete. The external implementation repository is GPLv3 and uses Boost/concurrent-queue dependencies; perform a license and dependency review before any integration, and do not vendor code as part of this issue.

## 11. Prototype boundary and graph completeness

The Rust primitive validates canonical node IDs, strict JSON field sets, child references, duplicate edges, empty operators, ineligibility reasons and cycles across the full root-reachable graph before semantic pruning. Structurally unreachable/orphan nodes are rejected. This avoids falsely labelling later AND-siblings as orphans when an earlier sibling makes the conjunction impossible. It computes exact minimal antichains only within the caller-supplied graph and configured set bound. Enumeration overflow returns an explicit error so callers can abstain. A well-formed graph is **not** proof that the graph contains every mandatory claim obligation, relation, defeater or approved alternative. The upstream claim/profile compiler must supply an authenticated, versioned and closed obligation graph; this module must not infer graph completeness from a hash or successful enumeration.

The shared fixture gives both Rust and Python implementations the same expected completion/cutset vectors for an OR-of-ANDs example, a shared common-cause dependency and an already-satisfied alternative. The Python checker uses its own exact-field validation, structural DFS, recursive traversal and set operations; it does not call Rust or consume Rust output. Both implementations compare minimal hitting-set results against a brute-force powerset oracle and verify double-transversal duality for every non-empty hypergraph over three vertices (127 families). These are exhaustive small-instance algorithm checks, not operational assurance trials.

## 12. Delivery order

1. Freeze blocker categories, AND/OR schema and disposition semantics.
2. Implement exact minimal-cutset enumeration for small bounded graphs with golden vectors.
3. Implement an independently authored oracle and metamorphic controls.
4. Add common-cause and unknown-lineage blockers with proof witnesses.
5. Project eligible blocker/action pairs from #7882/#7922's existing owner catalogue; do not fork the catalogue.
6. Integrate robust EVSI only after authority, calibration and graph parity gates pass.
7. Add a separately preregistered benchmark extension before evaluation.

## 12A. Upstream assurance-disposition boundary

The reference evaluator is an advisory consumer of the source-bound assurance disposition contract. In the shared robustness base (#7906), an empty mandatory-obligation set is `UNVERIFIED` when it also removes the intrinsic claim-identity, evidence-integrity and producer-authority hard-gate declarations; a genuinely missing evidence packet with known mandatory obligations remains `INCOMPLETE`. The frozen assurance-state vector corpus now contains 13 cases, including subject-time interval controls. These upstream semantics must remain distinct when blocker graphs are derived: missing obligation-universe evidence is not the same as an unverified gate policy.

## 13. Non-goals

No compensatory confidence score, duplicate claim compiler, replacement for proof composition, autonomous test execution, engineering acceptance, physical work authorization or claim of SOTA superiority before blinded prospective comparisons.
