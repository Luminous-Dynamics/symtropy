# EV Depot AC Feasibility Screen v0.1 — design and evidence contract

**Status:** Rust source and adversarial unit tests authored in an isolated crate. CI/compilation status is pending at this commit.

## Parent problem and composition

This is a narrow technical child of [EV-DEPOT-CAPACITY-001 #2139](https://github.com/Luminous-Dynamics/symtropy/issues/2139). It consumes a proposed charging schedule; it does not replace the schedule optimiser. It composes with:
- #7941 mission-level cargo service and cost accounting;
- #7950 deterministic Rust mission kernel (route payload/energy constraints remain upstream);
- #7983/#7984 pinned T3CO comparison protocol;
- #7970/#7971 South African duty-cycle data admission;
- #8007 evidence-bounded mission capability claim.

The work is tracked in [#8125](https://github.com/Luminous-Dynamics/symtropy/issues/8125).

## Paradigm shift

Do not treat a depot connection as a scalar kW budget. A charging profile is an electrical injection at a particular bus, time and power factor. It must be evaluated against voltage, branch-current and transformer apparent-power limits. Reverse export is not automatically harmless: it can overload a branch in the opposite direction. Charging schedules therefore require an independent network-feasibility gate, separate from the fleet optimizer.

## Formulation

For each non-slack bus, constant complex demand is (S_i=P_i+jQ_i). Per-unit current is (I_i=overline{S_i/V_i}). For each radial branch, the backward sweep accumulates downstream bus and child-branch current; the forward sweep applies (V_j=V_i-Z_{ij}I_{ij}). The solver iterates until the largest voltage update is within declared tolerance or the iteration bound is exhausted.

Bases:

[
Z_{base}=rac{V_{LL,base}^2}{S_{3\phi,base}},qquad
I_{base}=rac{S_{3\phi,base}}{\sqrt{3}V_{LL,base}}.
]

Branch loss is accumulated as (|I_{ij,pu}|^2 R_{ij,pu}S_{base}). Source apparent power is checked against declared transformer MVA rating. Branch current magnitudes are checked against line ampacity. Bus voltage magnitudes are checked against declared limits.

The sign convention is explicit: positive P/Q is consumption; negative P/Q is generation/injection. The slack bus is a reference source and its bus injection must be zero; source P/Q/S is solved from downstream branch currents. This prevents a slack-bus load from being silently ignored.

## Why separate equipment feasibility from operating reserve

A plan below equipment nameplate is not automatically a good operating plan. The caller must provide a versioned reserve policy: maximum branch loading, maximum transformer loading and voltage headroom. The reference has no universal 90% default. The policy is returned in the screen result so a selected charge setpoint cannot be interpreted without its assumptions.

The charging screen enumerates a finite, bounded candidate grid (maximum 100,001 setpoints), then selects the greatest candidate that passes both the physical AC screen and the explicit reserve policy. This is exact only over that finite grid and model. It does not assume monotonic feasibility or binary-search across untested points.

## Adversarial test families

The crate currently authors 19 deterministic unit tests:
- valid base radial feeder converges, passes and balances source power against load, generation and losses;
- more charging load raises source import/losses and lowers distal voltage;
- branch and transformer overloads reject a candidate;
- reverse power flow retains negative signed source P but checks ampacity using current magnitude;
- multiple-parent and disconnected topology reject;
- duplicate/empty bus IDs and nonzero slack-bus P/Q reject;
- non-convergence is indeterminate, never feasible;
- non-finite arithmetic cannot produce a feasible output;
- invalid power factor, unknown charging bus and invalid reserve policy reject;
- candidate grid is resource-bounded and includes a non-step-aligned endpoint;
- stricter reserve cannot select more charging power;
- an already reserve-violating baseline returns no feasible charge candidate.

## SOTA and external-validation context

### Independent distribution-engine parity

The current PowerModelsDistribution.jl documentation publishes maximum bus-voltage differences against its OpenDSS reference of about 3.77×10⁻⁶ p.u. on IEEE 13-node, 6.81×10⁻⁸ p.u. on IEEE 34-node and 4.02×10⁻⁸ p.u. on IEEE 123-node cases. These are source-reported results for its matched cases and conventions; they are not results for this crate. PowerModelsDistribution exposes unbalanced ACP/ACR formulations and explicit-neutral formulations, which is a more meaningful next target than expanding a balanced radial custom model indefinitely.

The pandapower 3.5.6 documentation describes asymmetric three-phase power flow using a sequence-frame approach. Its documented solver support has model-specific restrictions (including transformer grounding/vector-group assumptions). The new isolated workflow therefore pins 3.5.6 for an initial balanced comparison only; it does not claim phase-aware parity.

### Real logistics data and depot planning

Paper et al., “Assessing battery electric truck feasibility in heavy-duty logistics fleets: Insights from GPS-based energy simulations and charging load profiles,” *eTransportation* 29 (September 2026), DOI 10.1016/j.etran.2026.100616, reports 1 Hz/10 Hz GPS data covering 150 N3 trucks, six German logistics companies, 2.15 million km and 44,386 operating hours. The authors publish source code and a derived dataset on GitHub/Zenodo (Zenodo record 16411298). The paper reports depot charging as the dominant energy source in its default scenarios, with destination charging reducing public-station reliance; its route/fleet assumptions are specific to the studied German operators. This gives us a concrete open-data reproduction target before requesting private South African telematics.

Moon, Hanif and Ahmed, “Grid-resilient charging management for depot-based electrified fleets,” *International Journal of Electrical Power & Energy Systems* 176 (March 2026), article 111746, DOI 10.1016/j.ijepes.2026.111746, jointly considers charger sizing and time-dependent depot schedules with demand charges, installation costs and operations. Its abstract reports scenario-specific cost benefits for coordinated depot charging. Its data is stated as available on request, so it is a method comparator rather than an immediately open dataset.

FASTSim and T3CO remain strong specialist baselines for vehicle energy/performance and lifecycle cost. This AC screen complements them; it does not reproduce their powertrain or TCO models.

A strong unbalanced feeder implementation must be compared against established solvers, not a hand-authored balanced reference alone. The PowerModelsDistribution.jl documentation publishes maximum bus-voltage differences against OpenDSS of approximately (3.8\times10^{-6}) p.u. on IEEE 13-node, (6.8\times10^{-8}) p.u. on IEEE 34-node and (4.0\times10^{-8}) p.u. on IEEE 123-node cases. These are source-reported cross-engine values under that software's matched cases and conventions, not results from this crate.

A 2026 heavy-duty logistics study reports GPS-based analysis of 150 diesel trucks and 2.15 million km, coupled with charging-load profiles. It reports depot and destination charging shares and high-power depot peak loads, reinforcing that duty-cycle energy and grid capacity must be coupled. These are study-specific results, not South African operating forecasts.

FASTSim and T3CO remain strong specialist baselines for vehicle energy/performance and lifecycle cost. This AC screen complements them; it does not reproduce their powertrain or TCO models.

## External validation ladder

1. Reconcile base kV/MVA, source settings, impedance units and load sign conventions against a pinned OpenDSS and/or pandapower balanced case.
2. Capture engine version, wrapper version, input digests, solver flags, convergence, bus voltages, branch currents, source P/Q/S and losses.
3. Do not average engine disagreements; classify unresolved modelling differences as indeterminate.
4. Move to phase-specific IEEE 13/34/123 feeders using OpenDSS, pandapower asymmetric three-phase and/or PowerModelsDistribution.jl, with their modelling limitations recorded.
5. Only then consider three-phase OPF, grid-aware charge scheduling and dual-price reconciliation.
6. Never call marginal-loss factors DLMP. A DLMP requires a stated OPF/market formulation, dual conventions and finite-difference re-solve audit.

## Claim ceiling

`PASS_BALANCED_AC_SCREEN` means only that this candidate passed the stated balanced radial constant-PQ model and named limits. It does not establish real-feeder accuracy, phase-specific voltage, protection, distributor acceptance, NRS compliance, V2G permission, road-vehicle approval or safe live operation.
