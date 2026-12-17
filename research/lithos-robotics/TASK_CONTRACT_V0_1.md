
# Robotic Construction Task Contract v0.1

**Status:** proposed state machine and data contract; not implemented or formally verified.  
**Parent:** LITHOS Robotics (README.md)

## 1. Purpose

A task contract defines the permitted transition from an approved construction intent to a physically executed and independently accepted result.

The contract separates planning, authority, execution, observation, verification, and acceptance. It prevents a planner or executing robot from authorizing its own work or declaring its own output accepted.

## 2. Required task fields

A task record should include:

- task ID and revision;
- parent task / dependency IDs;
- component IDs and revisions;
- site and coordinate-frame identifiers;
- target geometry and tolerance specification;
- permitted robot platforms and tools;
- payload, reach, stability, and environmental envelope;
- preconditions and exclusion-zone requirements;
- deterministic safety constraints and interlock references;
- task plan and plan hash;
- required calibration records;
- authorization identity, scope, and expiry;
- execution timeout and recovery policy;
- required observations and inspection methods;
- acceptance predicate and verifier identity;
- evidence bundle references;
- current state and state-transition history.

The contract must not contain hidden actuator-level authority. Hardware safety limits remain enforced by the robot's independently engineered safety system.

## 3. State machine

Draft → Simulated → Authorized → Ready → Executing → Observed → Verified → Accepted

Alternative terminal or holding states:

- Rejected: acceptance predicate failed.
- SafeHold: execution paused in a defined safe state.
- Recovery: authorized recovery procedure is active.
- Aborted: task terminated without acceptance.

### State definitions

| State | Meaning | Permitted next states |
|---|---|---|
| Draft | Intent and dependencies recorded | Simulated, Rejected |
| Simulated | Required model checks completed and assumptions recorded | Authorized, Rejected |
| Authorized | Valid authority grants bounded task scope | Ready, Rejected |
| Ready | Preconditions, tools, calibration, exclusion zones, and safety interlocks checked | Executing, SafeHold, Aborted |
| Executing | Robot performs the bounded task | Observed, SafeHold, Recovery, Aborted |
| Observed | Raw execution observations captured | Verified, Rejected, SafeHold |
| Verified | Independent verifier evaluates evidence against acceptance predicate | Accepted, Rejected |
| Accepted | As-built result accepted; dependent tasks may be unblocked | Terminal |
| SafeHold | Motion / load / task is in a defined safe holding condition | Recovery, Aborted |
| Recovery | Approved recovery procedure is executing | Ready, Observed, SafeHold, Aborted |
| Rejected | Required acceptance predicate failed | Draft (new revision only), terminal |
| Aborted | Task stopped without acceptance | Draft (new task/revision only), terminal |

A state transition must be explicit, logged, and bound to the task revision. Invalid transitions fail closed.

## 4. Invariants

1. A task cannot execute without valid authorization.
2. Authorization is scoped to the task, component set, robot, tool, site, and time window.
3. Expired or revoked authorization blocks start and continuation where safe interruption is possible.
4. The executing robot cannot be the sole verifier of its own safety-critical result.
5. A missing, stale, contradictory, or out-of-calibration observation cannot satisfy an acceptance predicate.
6. A failed or unknown predecessor blocks dependent tasks.
7. A planner cannot alter deterministic safety limits.
8. Loss of localization, communications, or required sensor confidence triggers a defined safe response.
9. Emergency stop and certified machine safety functions remain independent of this task state machine.
10. Acceptance is immutable as a record; correction creates a superseding event with provenance.
11. Replay of an old task command cannot silently execute a new physical operation.
12. Every task outcome, including failure and abort, remains auditable.

## 5. Evidence bundle

The evidence bundle should include:

- task and plan hashes;
- component passport references;
- robot / tool / firmware identity;
- calibration and environment records;
- timestamped raw observations;
- command and state-transition trace;
- safety-system events;
- independent inspection measurements;
- verifier version and decision;
- acceptance or rejection reason;
- cryptographic integrity metadata.

Cryptographic integrity proves that a record has not changed since signing; it does not prove that the sensor was correct or the physical claim was true.

## 6. Recovery semantics

Recovery must be task-specific. Examples:
- stop motion and retain load;
- return to a known pose only if the path and load remain safe;
- transfer a suspended load to a qualified support;
- retreat from an obstruction;
- request human intervention.

The planner may request recovery but cannot bypass safety interlocks. An ambiguous physical state must not be resolved by guessing.

## 7. Verification plan

Before implementation is considered usable:
- enumerate all legal and illegal transitions;
- property-test state transitions and authorization expiry;
- inject duplicate, delayed, reordered, and replayed commands;
- inject missing, stale, contradictory, and malformed observations;
- test that failed predecessors block downstream tasks;
- test that executor self-report cannot satisfy independent verification;
- test recovery and abort paths;
- preserve deterministic replay fixtures.

Formal verification and hardware-in-the-loop testing remain future work.
