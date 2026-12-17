# EV Depot Time-Series Assurance v0.1

## Research/engineering decision

A fleet schedule is not qualified by checking only total daily energy, a charger-nameplate sum or one AC operating point. Charging sessions, battery departure requirements, shared EVSE resources, site import/export and feeder constraints must be evaluated over the same explicit timeline.

This first implementation composes the Rust balanced radial AC reference from
[#8126](https://github.com/Luminous-Dynamics/symtropy/pull/8126) and advances
[#8130](https://github.com/Luminous-Dynamics/symtropy/issues/8130). It does not
create a second network solver, vehicle energy model or depot optimizer.

## Executable v0.1 boundary

The isolated Rust crate at
`tools/ev-depot-timeseries-assurance` evaluates:

1. A contiguous schedule timeline whose feeder snapshots preserve the same
   network/equipment identity. Non-EV background P/Q may vary by interval.
2. Constant-power sessions with exact start/end boundaries. All session
   windows align to interval edges; interpolation is not performed.
3. Independent EVSE AC-input, DC connector-output and vehicle DC-acceptance
   power ceilings, plus a conservative one-session-per-EVSE rule until
   multi-output EVSE sharing is modelled.
4. Three explicit energy boundaries: AC input at the EVSE, DC energy at the
   connector, and energy stored in the battery. Separate integer basis-point
   efficiencies model AC-to-connector and connector-to-battery conversion.
   Feeder P/Q uses AC input; connector and battery energy are never substituted
   for site meter energy.
5. Separate EVSE conversion loss and battery-side loss. Site, connector and
   battery Wh are rounded downward only after aggregate integer numerators.
6. One mission contract per vehicle in v0.1. This prevents sequential missions
   from reusing independently supplied starting battery states without a route
   energy and SOC carry-over model.
7. Mission energy at exact departure boundaries. Every mission is reported,
   even when it misses. Charging after its departure does not count.
8. A balanced feeder screen for every interval, including signed source
   import/export, per-bus voltage and per-branch loading. Active import/export
   ceilings, site apparent-power capacity, equipment limits and explicit reserve
   margins are separate non-compensatory gates. Zero export is the default; no
   V2G authority follows.

Malformed schedules return typed errors. A power-flow non-convergence yields
INDETERMINATE, never PASS. A known voltage/current/transformer/site/departure
violation yields FAIL.

## Benchmark matrix

| Benchmark | Baseline | Required comparison |
|---|---|---|
| Timeline integrity | Hand-computable intervals | No gaps, overlap or hidden interpolation |
| Session occupancy | FCFS/EDF schedule traces from #2115 | No EVSE, connector or vehicle double-booking |
| AC/DC/battery energy | Hand calculation at each boundary | Exact integer energy and stage-by-stage loss reconciliation |
| Connector power | DC connector and vehicle acceptance ceilings | Never compare DC limits directly with AC inlet watts |
| PCC P/Q/S | Active import/export and apparent-power caps | Signed source flow and kVA capacity under exact interval load |
| Feeder feasibility | Balanced radial reference plus independent engine | Every interval, not daily average |
| Uncertainty/recourse | Deterministic scenario set first | Report worst interval and every missed job |
| Scalability | 30 vehicles × 24 h, then 100/500 vehicle cases | p50/p95 runtime, memory and objective/service parity |

## Proposed acceptance targets (not achieved)

- 100% of timeline intervals accounted for; any missing interval blocks PASS.
- Zero EVSE/connector/vehicle occupancy conflicts.
- Zero EVSE AC-input, DC connector-output or vehicle-acceptance limit violations.
- Zero omitted or double-counted AC/DC/battery energy channels.
- Exact small-fixture mission energy and departure feasibility.
- Zero false-feasible outcomes in frozen hard-negative network/service controls.
- 100/100 input/session ordering permutations produce equal structured reports.
- Zero accepted balanced-feeder violations on every interval.
- Long-term stretch: p95 under 30 s for 30 vehicles over 24 hours on a declared reference machine, with optimization gap only when a solver bound exists.
- No universal percentage saving target until the same fleet work, departure guarantees, feeder and tariff are compared.

## Competitive positioning

T3CO/FASTSim remain the external vehicle-powertrain and lifecycle-cost baselines
(#7983/#7984); this crate is not a replacement. The queue and charge-acceptance
owners (#2115/#2116/#2137) own scheduling and taper behaviour. #8126 owns the
balanced AC equations. #8127 owns phase-aware feeder cross-validation. #2139
owns minimum connection capacity and depot economics. #8130 owns the
time-series composition contract.

The differentiator worth testing is the evidence-linked chain from identical
mission service → interval charging schedule → measured/sourced meter boundary
→ feeder constraints → ZAR lifecycle cost, preserving each failure rather
than hiding it in an aggregate score.

## Next validation ladder

1. Run formatting, tests and warnings-denied Clippy on this exact crate.
2. Cross-check identical interval feeder snapshots against an independent
   network engine on the balanced reference.
3. Extend the schedule contract with SOC-banded charge acceptance and
   temperature/health derating from #2116/#2137.
4. Couple to phase-aware IEEE feeders from #8127; a balanced pass is not an
   unbalanced feeder pass.
5. Add an exact-output digest receipt and frozen external benchmark schedules.
6. Implement deterministic recourse only after the evaluator is stable, with
   FCFS, EDF, tariff-greedy and network-aware policies receiving identical jobs.
7. Reproduce the 2026 TUM heavy-truck open-data study through #8129, subject to
   dataset licence/privacy review, before attempting transfer claims for South
   African fleets.

## Claim ceiling

The tests and fixtures are software controls only. No depot is recommended,
no utility approval is obtained, no physical charger or vehicle is qualified,
no public-road authority is granted and no live schedule is dispatched. This
crate does not prove South African field reliability, TCO savings or superiority
to industry systems.
