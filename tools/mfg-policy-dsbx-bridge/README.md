# Symtropy ↔ DynaSchedBench interoperability bridge

**Package:** mfg-policy-dsbx-bridge/0.1.0  
**Upstream:** https://github.com/dsbx7/DynaSchedBench  
**Pinned upstream source:** 08975bf4a0473c5dff9177393bc6743db9ddc946 (the upstream pyproject at this commit reports version 0.3.0).  
**Benchmark paper:** Cao, Yuan and Liu, DynaSchedBench: Calibrated Dynamic Scheduling Benchmarks and Observability Paradox in LLM-based Scheduling Agents, ICML 2026, PMLR 306, 11669–11695: https://proceedings.mlr.press/v306/cao26z.html

## Why this exists

DynaSchedBench already supplies the dynamic scheduling substrate that Symtropy would otherwise have to build: calibrated instance/event generation, a simulator, trajectory evaluation, visualization, legal actions, and heuristic/metaheuristic/LLM agent interfaces. The research programme should not duplicate that simulator prematurely.

Symtropy adds a separate, optimizer-neutral policy boundary:
- Build a minimized decision envelope from the public DynaSchedBench observation, legal-action set and typed snapshot.
- Rank legal job/machine-group actions using deterministic operation rules.
- Choose a machine using a separate LIT/LWL/SPT machine rule.
- Bind the selection to the exact envelope digest.
- Independently check that the returned job/group/machine tuple is in the original legal-action set.

The initial emergency-job set from DynaSchedBench scenario context is forwarded only as a per-ready-job boolean and receives the same dominant base priority as native PDR. The runner passes the same initial emergency list to both native and bridge agents. This mirrors the snapshot-path PDR behavior; it does not import future event schedules or dynamically change the reset-time emergency set.

The bridge does not label simulator legality as qualification, whole-schedule feasibility, product acceptance or production authorization. That is the separation between a benchmark's legal-action API and Symtropy's evidence/admissibility layer.

## Two-stage PDR semantics

The native DynaSchedBench PDR agent uses two stages: compute operation priorities, choose the best operation, then choose a machine for that operation. The bridge follows the same structure rather than jointly sorting operation-machine pairs.

### Native operation rules

| CLI rule | Meaning | Score direction |
|---|---|---|
| spt | Shortest processing time | Lower |
| lpt | Longest processing time | Lower (negative processing time) |
| mwkr | Most work remaining | Lower (negative remaining work) |
| lwkr | Least work remaining | Lower |
| mopnr | Most operations remaining | Lower (negative remaining operations) |
| lopnr | Least operations remaining | Lower |
| fifo | First in, first out | Lower release time |
| lifo | Last in, first out | Lower (negative release time) |

For the pinned public-snapshot path, SPT/LPT operation priority uses the current operation's `proc_time_realized`. The upstream agent has a separate lightweight-state path that may use a minimum across per-machine processing times; this bridge does not claim to reproduce that alternate path. MWKR/LWKR use the sum of `proc_time_realized` for operations after the current operation, matching upstream `precompute_remaining_work` (nominal time is used only when the realized-time field is absent). Machine-SPT uses `proc_time_realized / machine.speed`; LWL uses the sum of scheduled machine-segment durations.

### Additional experimental operation rules

edd, least-slack, critical-ratio, scarcity-first, value-density, and priority are Symtropy extensions, not built-in DynaSchedBench PDR rules. Rules that need due date or job weight fail closed when the chosen observability profile does not expose those attributes.

### Native machine rules

| Rule | Meaning | Score direction |
|---|---|---|
| LIT | Least idle time / earliest availability | Lower available-from time |
| LWL | Least workload | Lower accumulated scheduled busy time |
| SPT | Shortest processing time on that machine | Lower machine-specific processing time |

The machine is selected only after the operation rule has ranked the job/group actions.

### Reproducible tie-breaking

The upstream PDR agent can use random tie-breaking among equal-priority operations and equal machine-selection scores. This bridge intentionally uses a deterministic variant:
1. Operation ties: job ID, then operation index, then machine group.
2. Machine ties: original order in the supplied legal machine-candidate list.

The selection receipt records this tie-break policy. Comparative runs must use the same tie policy across methods or report the difference explicitly; results should not be presented as exact reproduction of random-tie PDR without matching its seed and tie draws.

## Observability profiles

The envelope has strict L1, L2 and L3 profiles. These are bridge-defined exposure tiers to support controlled ablations; they are not claimed to reproduce the paper's exact prompt/profile content byte-for-byte.

- L1: current time, ready-operation attributes (including the scenario's initial emergency marker), machine availability/status/speed/workload, and legal actions.
- L2: L1 plus system progress counters and observed event counters.
- L3: L2 plus due date and job weight for jobs currently represented in the ready-operation set only.

The adapter projects fields explicitly. It does not forward the raw snapshot or raw observation dictionary. In particular, it excludes pending events, future event schedules, scenario IDs, random seeds, configuration hashes, dynamic scenario priors and evaluator-side terminal labels. Adding a field to a profile requires an explicit schema change and a named ablation.

## Invocation

Build the CLI with Cargo using the manifest at tools/mfg-policy-dsbx-bridge/Cargo.toml.

Rank one sanitized decision envelope with three arguments: operation rule, machine rule (LIT, LWL or SPT), and decision-envelope JSON path. Example: spt LIT decision-envelope.json.

### DynaSchedBench agent adapter

agent.py provides SymtropyDynaSchedAgent, implementing the public reset(scenario_info) / act(obs, legal_actions, env) protocol. Configure the CLI path with SYMTROPY_DSBX_BRIDGE_BIN or the constructor's binary_path.

The adapter uses public env.get_snapshot() only to create a sanitized projection. The raw environment object is never passed to the Rust ranker. A CLI timeout or error produces no fabricated action; an empty legal-action set returns None so the environment can advance. The adapter rechecks the exact selected tuple against the legal-action set before returning it.

### Paired multi-seed benchmark runner

benchmark_sweep.py runs native DynaSchedBench PDR and the Symtropy bridge on matched event streams. It generates each seed's stream twice and requires identical SHA-256 digests; both agents then receive deep copies of the exact same event objects. It stores the seed-specific input-model digest and event-stream digest, the full event stream, native and Symtropy raw trajectories with content hashes, DynaSchedBench evaluator metrics per episode, paired deltas per seed, and grouped means with normal-approximation 95% intervals.

Example from the bridge package directory:

    python benchmark_sweep.py \
      --seeds 42,43,44 \
      --operation-rules SPT,MWKR,FIFO \
      --machine-rules LIT,LWL,SPT \
      --profiles L1,L2,L3 \
      --native-tie-seed 424242 \
      --output-dir results/dsbx-paired-sweep

For a full native PDR grid, use SPT,LPT,MWKR,LWKR,MOPNR,LOPNR,FIFO,LIFO. Keep the generated manifest, events, JSONL episode results, paired summary and raw trajectories with any reported result.

**Interpretation warning:** native DynaSchedBench PDR uses seeded Python random tie-breaking; Symtropy uses deterministic identity/order tie-breaking. The sweep records this difference and uses a separate fixed `--native-tie-seed` (default `424242`) which is applied after environment reset. This decouples Python tie-break randomness from the event-generator seed and makes the native PDR tie stream reproducible. Unless tie behavior is harmonized or shown not to affect the task distribution, treat paired deltas as a comparison of policy-plus-tie-protocol variants, not a pure operation-rule effect. The 95% interval is a normal approximation; for formal claims use paired bootstrap or an appropriate small-sample procedure, stratified by benchmark family.

### Emergency-job policy parity

The pinned DynaSchedBench snapshot-path PDR can apply a dominant emergency-job priority from reset-time `scenario_info.emergency_jobs`. The bridge projects that initial set as a per-ready-operation boolean only; it never forwards the raw scenario configuration or future events. The Rust scorer applies the same `-1e9` base and preserves the selected operation rule within the upstream clamp. The paired runner derives the initial emergency list from the public reset observation and passes the same list to both agents. The snapshot-path behavior is frozen at reset, matching the pinned native PDR path.

DynaSchedEnv exposes both `get_snapshot()` and `get_light_state()`. The built-in `PDRAgent` prefers `get_light_state()` and then reads private `env._sim` to recover per-machine processing-time maps. Symtropy intentionally uses only `get_snapshot()`. For an apples-to-apples public-information comparison, the paired runner wraps the native `PDRAgent` in `PublicSnapshotOnlyAgentView`, hiding both `get_light_state` and `_sim`; the native agent therefore uses its official snapshot fallback. This comparator is reported as `PUBLIC_SNAPSHOT_ONLY_PDRAgent`, not as DynaSchedBench's default light-state PDR. The default light-state agent can be included as a separate privileged comparator, but its private per-machine map is a different information boundary.

The native PDR's Python `random.choice` tie stream is seeded separately from DynaSchedBench's NumPy event-generation stream. The paired runner exposes `--native-tie-seed` (default `424242`) and applies it after environment reset, so simulator setup does not consume the comparator's tie-break random stream.

## Evaluation plan

Use DynaSchedBench's generation, event streams, simulator, built-in PDR, GA/DE/PSO/CMA-ES/SA/TS/MOEA/NSGA-II agents, LLM agents and trajectory metrics as the external comparison substrate. Preserve its calibrated SESC/SSI configuration and report event profile, observability setting, seeds and metric definitions.

At minimum compare:
- Native PDR:SPT:LIT, PDR:SPT:LWL, PDR:SPT:SPT, and supported built-in operation-rule × machine-rule combinations.
- Corresponding Symtropy bridge rules under identical event traces, observation profiles and deterministic tie protocol.
- Stronger metaheuristic and learned agents supplied by the benchmark.
- L1/L2/L3 ablations with identical seeds and simulator budgets.

Measure makespan, flow time, tardiness/weighted tardiness, throughput, utilization, changed-operation ratio, start-time shifts, reschedule steps/frequency, schedule-edit intensity, runtime, failures and abstentions. Retain raw trajectories.

DynaSchedBench's observability paradox is a hypothesis to measure, not a reason to withhold useful information by default. Compare each profile across heuristic, metaheuristic and LLM policy families; report when added context helps, hurts or changes variance. Independently test whether SSI ordering is stable across policy classes rather than assuming one stress score is universally representative.

## Claim ceiling and limitations

- The bridge verifies DynaSchedBench interface legality only.
- It does not import qualification receipts or Mycelix authority in this increment.
- It does not certify that a simulator-legal machine is qualified for an external process, nor that a whole schedule is feasible under every future event.
- The Rust CLI is a deterministic baseline selector, not a learned optimizer.
- The tie-breaking protocol differs from the upstream PDR agent's random tie-break and must be reported.
- The focused Python tests use a fake environment to adversarially test the sanitizer and public agent protocol. CI additionally clones the exact DynaSchedBench source commit `08975bf4a0473c5dff9177393bc6743db9ddc946`, installs that source package, and runs a complete minimal-model episode for both native `PDRAgent(SPT, LIT, seed=42)` and the Symtropy bridge. Both resulting trajectories are recomputed through DynaSchedBench's own evaluator. This is a pinned simulator compatibility smoke, not a performance leaderboard result.
- The upstream snapshot is used only as input to a field-by-field sanitizer. No hidden future stream or evaluator label crosses the policy envelope.

This bridge remains part of Symtropy and follows the repository's own license. The upstream DynaSchedBench repository is Apache-2.0.
