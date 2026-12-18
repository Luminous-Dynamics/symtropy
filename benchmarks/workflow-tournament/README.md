# Creator Workflow Tournament — Corridor Pilot v0.1

This is a development pilot for [WORLD-EXPERIMENT-WORKFLOW-TOURNAMENT-001](https://github.com/Luminous-Dynamics/symtropy/issues/8209). It tests a narrow, reproducible creator-to-experiment workflow, not general engine quality.

## Question

Can an operator construct the same small world, preserve its authored invariants, create a controlled intervention branch, run both variants from the same qualified initial state, locate the first supported divergence, and hand the result to another operator for independent reproduction?

The fixture is deliberately symbolic and small. It avoids proprietary assets, complex collision solvers, and renderer-specific features. It is not a physical-fidelity or visual-quality benchmark.

## Scope and non-claims

The pilot evaluates:

- logical world construction against a frozen semantic specification;
- authored-invariant preservation;
- exact baseline/intervention identity and transition-profile binding;
- a deterministic, action-conditioned transition sequence;
- first-divergence localization;
- use of the existing world-experiment comparator's metric-specific pair report;
- independent reproduction from an exported evidence bundle.

It does not evaluate photorealism, general-purpose editor capability, rigid-body solver accuracy, sim-to-real transfer, causal identification in the physical world, or overall engine superiority.

The task pack is public and its oracle is disclosed. It is suitable for implementation debugging and a pilot only. Confirmatory editions must include evaluator-held task variants and hidden negative controls under #6754.

## Fixture layout

- fixtures/corridor-01/world.json — static semantic world.
- fixtures/corridor-01/initial-state.json — common pre-intervention state.
- fixtures/corridor-01/transition-profile.json — deterministic tick semantics.
- fixtures/corridor-01/task.json — operator instructions and required outputs.
- fixtures/corridor-01/oracle.json — disclosed development oracle.
- schemas/corridor-run-output.v0.1.schema.json — adapter-neutral run output contract.
- benchmarks/workflow-tournament/schemas/creator-workflow-event.v0.1.schema.json — explicit, privacy-bounded operator attempt/event ledger.
- benchmarks/workflow-tournament/fixtures/corridor-01/operator-events-example.json — disclosed sample with one failed attempt and one completed attempt.
- tools/verify-corridor-pilot.py — task-specific oracle and attempt-ledger checker.

### Coordinate and transition semantics

The world is a 9 × 5 integer grid. Coordinates are (x, y), origin at the lower-left, x increases east, y increases north. Each cell is 1 metre for authoring convenience; no physical measurement claim is made.

The only traversable corridor cells are (1,2) through (7,2). The agent begins at (1,2); the goal is (7,2). Door-main occupies (4,2) and begins closed.

The simulation is a deterministic discrete transition system:
1. Tick 0 is the exact initial state.
2. At each subsequent tick, apply any declared intervention scheduled for that tick.
3. Attempt one eastward cell transition.
4. If the next cell is not traversable or is occupied by a closed door, retain the current agent tile.
5. Record the post-transition state for that tick.

The treatment branch opens Door-main at tick 3, before movement on that tick. The baseline branch makes no intervention. No random numbers are used.

Both branches must have identical static scenario, initial-state and transition-profile digests. The intervention is a run-time state change, not an authored-world edit.

## Required operator workflow

1. Create the scene using the engine's ordinary authoring path. Use only built-in primitives or symbolic objects; do not import a prebuilt engine-specific scene.
2. Export the canonical semantic projection. The semantic projection includes only scenario_id, revision, coordinate_frame, grid, topology and semantic_objects; display title and presentation fields are excluded. Canonicalization uses UTF-8 JSON with lexicographically sorted object keys, compact separators and non-finite numbers rejected. Sort topology.walkable_cells by (x,y) and semantic_objects by semantic_id; preserve ordering only for arrays whose order is semantic (for example, traces and event sequences). Editor selection, viewport/camera state, node insertion order, entity allocation IDs and renderer frame count are non-semantic.
3. Validate the authored invariants before execution. A missing corridor cell, displaced door, changed start/goal, or unsupported coordinate frame must fail.
4. Create baseline and intervention runs from the same exact initial state and transition profile.
5. Export run records conforming to corridor-run-output.v0.1.schema.json plus the existing experiment manifests and evidence artifacts required by #8191/#8200.
6. Use the existing comparator to produce a task-success pair report. The pilot checker requires the report's task-success disposition to be COMPARABLE; it does not replace the comparator or verify artifact bytes itself.
7. Give the complete exported bundle to a second operator on a clean workspace. The second operator must reproduce both traces and the first-divergence result without relying on the first operator's local cache, editor state, or untracked files.

## Expected development oracle

- Both branches are identical through tick 2.
- The first state divergence is tick 3.
- Baseline: the agent remains at (3,2) because Door-main is closed.
- Intervention: Door-main opens and the agent moves to (4,2) on tick 3, reaching (7,2) on tick 6.
- The declared corridor, start, goal and door location remain unchanged.
- The pair's task-success inputs and evidence must independently pass the comparator.

The exact expected traces are in oracle.json. This is a disclosed fixture oracle, not blind evaluation.

## Metamorphic and negative controls

Run these as separate attempts and retain every attempt in the denominator:

- reorder authoring nodes or semantic object insertion order: semantic digest must remain unchanged;
- change viewport/camera or editor selection: semantic digest must remain unchanged;
- remove a corridor cell or move the door: invariant validation must fail;
- change the initial state in only one branch: pair must not be reported COMPARABLE;
- change the transition profile in only one branch: pair must not be reported COMPARABLE;
- corrupt or stale one evidence artifact: the comparator must return INVALID, not COMPARABLE;
- reuse a capture/receipt from a different scenario digest: evidence qualification must fail;
- omit an attempt or only export successful attempts: denominator audit must fail.

The task-specific checker intentionally does not duplicate evidence hashing, path safety, schema validation or custody. Those remain with #8191/#8200 and #6754.

## Running the checker

From the repository root:

    python3 tools/verify-corridor-pilot.py \
      --baseline /path/to/baseline-run.json \
      --intervention /path/to/intervention-run.json \
      --comparison /path/to/pair-comparison.json

The checker uses only the Python standard library. It validates strict JSON, the known development fixture digests, exact expected traces, declared intervention lineage, invariant results, and the comparator's task-success disposition.

## Operator attempt/event ledger

A benchmark attempt is not only its successful final run. The event ledger records explicit task/attempt boundaries, stage changes, high-level operations, errors, recovery, help/manual intervention, execution, comparison, verification, handoff and independent reproduction. Failed, incomplete and abandoned attempts must remain in the denominator.

Clock semantics:
- `event_seq` is strictly increasing within each attempt.
- `monotonic_ns` is strictly increasing within the same `clock_domain_id`; only monotonic differences within a clock domain are used for elapsed time.
- `timestamp_utc` is an audit timestamp, not the duration clock.
- Explicit stage and pause/resume events define activity; do not infer user inactivity from keystrokes or mouse movement.

Privacy boundary:
- `operator_id` is a benchmark pseudonym, not a name or account ID.
- Record high-level operation classes and interaction source, never raw prompts, typed text, screen recordings, keystrokes or personal content.
- Engine/version/adapter/extension identities are declared per event and retained in the environment manifest.
- Manual help, scripts, plugins and external tools must be recorded rather than silently normalized away.

The sample ledger includes one failed attempt and one completed attempt. It is a schema/wiring fixture, not a measured operator result.

**Completeness boundary:** this validator can establish that every *recorded* attempt has a terminal event, contiguous per-attempt sequence numbers and internally consistent timing. A self-reported export cannot prove that no attempt was omitted before export. Its report therefore marks `attempt_completeness` as `UNATTESTED_WITHOUT_INDEPENDENT_CUSTODY`. Confirmatory comparisons must reconcile these records against an independent runner/operator attempt registry and custody process under #6754; otherwise attempt-denominator completeness is not qualified.

## Benchmark protocol and comparison fairness

Initial comparison candidates for a pinned benchmark edition:

- Unreal Engine 5.9;
- Unity 6.7 LTS;
- Godot 4.8;
- Bevy 0.20;
- Symtropy at a pinned commit/release.

Versions are frozen per edition, not silently upgraded during the tournament. Each adapter must disclose native editor capabilities, scripts, plugins, external services, manual steps, training and setup time. Report native and extension-assisted tracks separately.

Use a randomized crossover order where practical. Stratify operator familiarity. Separate training, setup, active task time, wall-clock time, failure recovery and handoff/reproduction time. The correctness oracle is identical across engines; rendering appearance is not scored in this pilot.

## Metrics and prospective targets

Keep metrics disaggregated:
- task acceptance and authored-invariant preservation;
- branch construction and run completion;
- first-divergence tick accuracy;
- false acceptance on corrupted/stale evidence;
- independent reproduction success;
- active task time, wall-clock time, setup/training burden and recovery time;
- CPU/GPU time, peak memory, energy and evidence bundle size when instrumentable.

Prospective pilot targets (not achieved results):
- 100% accounting of attempted tasks, branches and failed/incomplete runs;
- zero false acceptance on the disclosed hard-negative controls;
- at least 95% independent reproduction on a sufficiently sized, preregistered pilot;
- no productivity advantage credited to an output that fails correctness or evidence gates.

A later confirmatory study may test a 25% median active-time reduction against the strongest matched comparator, but only after the pilot estimates variance and a preregistered practical margin/sample design is frozen under #6806.

## Ownership

- #8209 owns the neutral cross-engine task protocol and comparative workflow scorecard.
- #1395 owns the typed authored/procedural creator document and graph semantics.
- #8176/#8186 own the in-engine read-only Observatory presentation.
- #8191/#8193/#8200 own run manifests, comparability and artifact integrity.
- #6754 owns custody, privilege separation and complete attempt accounting.
- #6806 owns estimands, uncertainty, sequential inference and stopping.
- #8075/#3543/#1245 own replay, branch-stable randomness and causal-history semantics.

This fixture is a composition test. It must not create a parallel world authority, evidence vault, evaluator or statistical owner.
