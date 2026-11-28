# CFI-Space Falsification-Oriented Active Observation v0.1

Status: research specification; not an implementation or qualification result.

Issue: [#7956](https://github.com/Luminous-Dynamics/symtropy/issues/7956)

Composes with:
- CFI-Space #7828 / #7829 — counterfactual fault corpus and scorer.
- #7943 — Symthaea temporal observer witness adapter.
- #7944 — matched spacecraft pose baselines.
- Existing EVSI-driven active-observation research — decision value and resource costs.
- Existing SE(3) observability/Fisher-information work — geometric observability.

## 1. Research question

Can a perception system select an admissible next observation that is expected to distinguish competing explanations, expose a shared dependency, or falsify its current pose/health hypothesis before a decision deadline?

This is not generic confidence maximization. A high-information observation may be irrelevant to the operational decision, and a low-novelty observation may be essential for detecting slow drift.

The candidate must be able to return:

- `CHALLENGE_PROPOSAL`: one eligible proposal selected under the frozen policy.
- `NO_DISCRIMINATIVE_OBSERVATION`: eligible proposals exist but do not distinguish the relevant hypotheses.
- `NO_ADMISSIBLE_OBSERVATION`: no proposal satisfies capability, scope, dependency, timing and resource constraints.
- `INSUFFICIENT_EVIDENCE`: the current evidence cannot support a defensible proposal ranking.

These are research dispositions only. They do not command sensors or authorize spacecraft motion.

## 2. Threat model and falsification objective

The evaluator constructs a finite hypothesis set H containing nominal and faulty explanations. Examples include:

- nominal target motion;
- shared clock offset or drift;
- shared extrinsic calibration bias;
- incorrect target geometry / CAD revision;
- illumination-only appearance change;
- translated-image geometry corruption;
- slow calibration drift with low framewise novelty;
- sensor-local degradation;
- multiple candidate observations sharing the same clock, optics or calibration lineage.

For a candidate-visible evidence cut E and proposal a, define a preregistered discrimination score over the surviving hypothesis set. A proposal is useful only when its possible outcomes separate hypotheses that imply materially different downstream dispositions.

Do not equate representation surprise, entropy reduction, pose-region shrinkage or numerical sensor agreement with falsification.

The evaluator retains hidden truth and expected outcomes. Candidate inputs contain neither injected-fault labels nor evaluator-only hypothesis identifiers.

## 3. Proposal contract

Each proposal must bind:

- stable proposal ID and proposal schema version;
- capability-profile ID and digest;
- proposal type and required hardware capability;
- preconditions and operating-envelope scope;
- acquisition start/deadline window;
- expected latency, energy and compute budget;
- observation-model ID, version and digest;
- source sensor, clock, optics, extrinsic and calibration dependencies;
- expected outcome vocabulary and missing/failed outcome semantics;
- failure modes and timeout behaviour;
- explicit `advisory_only=true` and `actuation_authority=false`.

The proposal catalogue is frozen before confirmatory evaluation. An unsupported capability is not silently simulated as available.

## 4. Candidate/evaluator separation

Candidate-visible inputs:
- current admissible evidence identities and digests;
- current pose/geometry disposition (without evaluator truth);
- temporal witness receipts admitted by #7943;
- declared dependency graph and uncertainty/observability summaries;
- frozen proposal catalogue and resource envelope.

Evaluator-only inputs:
- true injected fault and parent clean episode;
- counterfactual observation outcomes for each proposal;
- hypothesis equivalence classes and expected discrimination labels;
- hidden split identity and scoring key.

The evaluator must verify that no hidden field leaks into candidate input, output or selection receipt.

## 5. Comparison arms

1. Fixed observation schedule.
2. Random eligible proposal.
3. Pose-confidence / pose-entropy heuristic.
4. Maximum Shannon information gain.
5. Fault-hypothesis entropy reduction.
6. Existing EVSI policy under declared mission loss.
7. Falsification-oriented selector: maximize worst-case discrimination among surviving hypotheses subject to the same budget.
8. Oracle selector with evaluator-only outcomes (upper bound only).

All arms receive identical candidate-visible evidence, proposal catalogue, resource budgets and deadlines.

## 6. Frozen v0.1 scenario matrix

| Scenario | Hidden condition | Candidate challenge objective |
|---|---|---|
| Shared clock | RGB/event estimates agree under common clock offset | Request independently timed evidence |
| Shared extrinsic | RGB/event estimates agree under common transform bias | Request independent geometric reference or viewpoint |
| Shared target model | Modalities agree against wrong CAD revision | Challenge model/part geometry |
| Translation corruption | Appearance plausible; keypoints/topology changed | Reject translated calibration evidence |
| Illumination-only novelty | High temporal surprise without target motion | Separate appearance from geometry |
| Slow drift | Low surprise but accumulating timing/calibration error | Trigger independent check before unsafe acceptance |
| Shared observation lineage | Two proposals reuse same clock/optics | Do not count as independent corroboration |
| Unresolvable | No proposal distinguishes hypotheses within budget | Explicitly abstain |

Counterfactual siblings remain grouped under one independent target/session/trajectory unit and cannot cross splits.

## 7. Scoring

Report separately:

- correct hypothesis falsification/discrimination by fault family;
- time and number of observations to discrimination;
- silent common-cause acceptance after an available challenge opportunity;
- false challenge rate on nominal episodes;
- decision loss before and after the observation;
- regret against evaluator oracle;
- independent-evidence gain after dependency accounting;
- correct no-observation/abstention rate;
- latency, energy, compute and memory;
- per-stratum performance for target, target family, renderer, sensor rig, trajectory and illumination.

Use independent-unit denominators and cluster confidence intervals by the declared target/session/trajectory grouping. Do not treat frames or counterfactual siblings as independent samples.

## 8. Deterministic controls

Required positive controls:
- a proposal with an independent timebase distinguishes shared-clock corruption;
- a qualified geometry challenge distinguishes wrong target-model revision;
- a slow-drift episode selects a check even when temporal surprise is low;
- an unresolvable episode returns an explicit no-observation disposition.

Required negative and metamorphic controls:
- agreement under a shared bias never counts as independent confirmation;
- duplicated proposal IDs, stale profiles, mismatched capabilities and changed observation-model digests fail closed;
- proposal-order permutations preserve deterministic tie-breaking;
- adding an infeasible or dependency-sharing proposal cannot improve independent-evidence score;
- high entropy reduction without decision-loss reduction cannot win solely on entropy;
- hidden evaluator truth never enters candidate-visible artifacts;
- missing, late or failed observations remain explicit and cannot be converted to nominal outcomes.

## 9. Proposed target gates

These are research targets, not achieved results or mission requirements:

- zero inadmissible proposals in deterministic negative controls;
- zero false independent-corroboration claims in enumerated shared-dependency controls;
- at least 95% correct discrimination on a preregistered synthetic challenge suite at false-challenge rate <=1%;
- at least 25% lower median time-to-falsification than fixed schedule on challengeable fault families at matched resource budgets;
- explicit abstention in 100% of deterministic unresolvable/out-of-scope cases;
- exact replay determinism and independent challenger receipt parity.

Finite synthetic results establish scorer/contract conformance only. Public-real, blind, HIL and physical evidence tiers remain separate.

## 10. First implementation boundary

The first executable increment should be a small Rust scorer and independent challenger over a frozen synthetic proposal/observation corpus. It should validate proposal identity, scope, capability, dependency accounting, resource limits, deterministic selection receipts and outcome joins.

Do not:
- add sensor drivers or actuator calls;
- route Symthaea FEP/action-selection output into this path;
- promote temporal surprise to calibrated fault probability;
- let a challenge proposal qualify pose or authorize a maneuver;
- duplicate the EVSI kernel or geometric observability implementation.

The existing independent sensing/action admission and pre-effect gates remain authoritative.

## 11. Claim ceiling

This document defines a research benchmark. It does not establish source authenticity, sensor independence in physical hardware, physical truth, flight readiness, HIL qualification, certification or maneuver authority.


## 12. Executable falsification evaluator v0.1

The research branch now includes a Rust evaluator that accepts a candidate-visible proposal receipt and a separate evaluator-only key. The candidate receipt contains capability profile, operating scope, timing/energy budgets, observation-model identity and digest, dependency lineage, outcome vocabulary, and explicit advisory-only/no-actuation fields. The evaluator key contains hidden hypothesis IDs, downstream dispositions, and counterfactual outcomes per proposal. The candidate does not receive those outcome maps or hypothesis identifiers.

For each eligible proposal, the evaluator independently computes the fraction of materially different downstream-disposition pairs that the observation could distinguish, plus the rate at which it splits hypotheses that share the same downstream disposition. Eligibility is checked against declared capability, operating scope, completion deadline, energy budget and advisory-only boundary. The evaluator reports the oracle-best eligible proposal and candidate discrimination regret. It verifies that explicit NO_ADMISSIBLE_OBSERVATION and NO_DISCRIMINATIVE_OBSERVATION dispositions are justified by the evaluator key. The tool is a benchmark evaluator, not a live proposal selector or sensor controller.

The frozen candidate and evaluator fixtures are synthetic and contain no flight data. Their separate files model the candidate/evaluator custody boundary; a real evaluation service must preserve that access separation operationally.


The executable v0.1 also separates raw discrimination from independent-evidence gain. A candidate-visible dependency declaration is not trusted as proof of independence: the evaluator key carries authoritative current-evidence and proposal dependency lineage, and mismatches fail closed. A proposal sharing any declared dependency with the current evidence is reported as non-independent for corroboration scoring, even if its raw outcomes happen to split some hypotheses. This is a conservative lineage-overlap proxy, not a physical sensor-independence proof.


The synthetic corpus also includes a symmetric-pose-flip challenge. A monocular RGB/event consensus that shares the existing optics, clock and target geometry cannot separate a nominal pose from a mirrored keypoint solution. A separate asymmetric-view/parallax observation with non-overlapping declared dependency lineage can separate the nominal, flipped and occluded hypotheses. This is motivated by published DINOv3 SPEED+ results that identify mirrored keypoints on symmetric Tango geometry as a recurring catastrophic-flip mechanism; the fixture itself is synthetic and does not reproduce those HIL frames.
