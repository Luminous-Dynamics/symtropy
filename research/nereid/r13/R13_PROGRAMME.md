# NEREID R1.3 — First Four programme

## Decision

R1.3 establishes the audit boundary for an eventual H0–H3 design comparison. It does not select a hull. It compiles requirements, checks data completeness and defines experiments that can later be run by qualified naval architects and specialist tools.

## Paradigm shifts

1. **Contract-first engineering.** Each branch has a frozen service contract: people, crew, payload, schedule, speed, range, endurance, comfort, reserves, route-season distribution, port envelope and regulatory assumptions. The compiler derives obligations but does not fill missing owner decisions.
2. **Evidence-carrying geometry.** Stable component IDs, topology/configuration hashes, parameter provenance and dependency links travel with geometry. Changes invalidate affected results; mutation tests detect missing links.
3. **Robust mission distributions.** Evaluate correlated route, metocean, loading, occupancy, hotel demand, degradation and schedule scenarios. Statutory and emergency cases remain hard constraints, not low-probability weighted objectives.
4. **Design for observability.** Before construction, specify sensors, installation, calibration, time quality, uncertainty, failure domains, retention and provenance for every important claim.
5. **Decision-aware experiments.** Select the next simulation or physical test by expected value of information (EVSI) and decision impact, not generic surrogate uncertainty reduction alone.
6. **Capability-based resilience.** Test retained functions under component, subsystem, compartment, common-cause, cyber, PNT and shore-infrastructure failures. Redundant components do not automatically provide independent capabilities.
7. **Ocean-network-aware design.** Co-design vessel, ports, repair capability, energy/fuel supply, refuge, waste reception and shore-power access. Port data must be sourced, versioned and time-bounded.
8. **Whole-life energy and exergy.** Keep fuel chemical energy, shaft work, electrical generation, battery charge/discharge, heat recovery, avoided energy and exergy distinct. Battery discharge and avoided propulsion are not primary generation.

## First Four hypotheses

- **H0 Oceanic control:** full-displacement monohull control family.
- **H1 Fine entry:** investigate resistance and wave-response behavior across speed and sea-state distributions.
- **H2 Fuller beam:** investigate usable volume, initial stability, roll response, resistance and structural mass together.
- **H3 Twin hull:** investigate transverse stability and deck-area potential against bridge-deck slamming, structural weight, resistance/interference, draft, beam and port-access penalties.

Numeric geometry bounds remain null until the branch-specific service contract and naval-architect review establish defensible ranges.

## Contract separation

Mode A yacht, Mode B passenger-ship and Expedition/Science are separate design branches. A parent programme may share requirements, but frozen passenger, crew, escape, lifesaving, fire, subdivision and authority evidence must not silently flow between branches.

## Fair comparison rules

Paired candidates must share the exact service-contract digest, route ensemble, loading / payload cases, schedule, comfort and reserve requirements, environmental assumptions, accounting boundaries and objective units. Report both:

- **Matched-envelope:** hold principal dimensions / displacement / conditions fixed to isolate system effects.
- **Matched-service:** permit dimensions to vary while delivering the same service.

Do not mix the two.

## Multi-fidelity execution

1. Analytical screening and dimensional checks.
2. Low-fidelity geometry and hydrodynamic screening.
3. Medium-fidelity CFD / structural models calibrated against reference cases.
4. High-fidelity analysis for finalists and critical cases.
5. Sealed independent holdouts, never used for tuning.
6. Physical model and component tests with declared similarity and uncertainty.
7. Instrumented sea trials with pre-registered matched-window analysis.

A proposed planning budget is 64 low-, 16 medium-, 6 high-fidelity and 8 sealed-holdout evaluations. It is a budget hypothesis, not completed analysis. EVSI may reallocate the budget; holdouts remain sealed.

## SOTA comparison

Compare against a naval-architect-led DOE baseline, NSGA-II, MOEA/D, multi-fidelity Bayesian optimization and RHODA-inspired robust voyage optimization under the same solver/compute budget. Report hypervolume, epsilon indicator, feasible-solution yield, wall-clock, solver calls, regret against a high-budget reference frontier, out-of-distribution degradation, interval calibration and decision regret. No optimizer is universally superior on the basis of one design space.

## Engineering gates

G0: freeze separate service contracts.
G1: approve units, coordinate systems, loading cases and route ensemble.
G2: generate versioned, valid H0–H3 geometry and verify access/manufacturability.
G3: close mass/CG and independently verify hydrostatics.
G4: perform resistance, propulsion, seakeeping and structure V&V with uncertainty.
G5: integrate power, energy, thermal, water, habitat and recovery.
G6: independent naval architect, flag, class and specialist review.
G7: physical tests, model tests, HIL/PHIL where applicable, and sea trials.

Queued jobs, synthetic fixtures, AI confidence scores or unvalidated simulations are not gate passes.
