# Symtropy Fusion Assurance v0.1

**Status:** research prototype  
**Repository:** Luminous-Dynamics/symtropy  
**Implementation:** research/fusion-assurance  
**Scope:** energy accounting, limited reliability screening, weighted uncertainty, finite-state EVSI

## Purpose

Fusion programmes often report quantities at different boundaries: fusion energy per successful event, energy incident on target, energy stored in a pulsed-power driver, wall-plug electricity, gross electricity, and net grid export. These values are not interchangeable.

This work creates a small, inspectable evaluator that makes its boundaries explicit and refuses to turn nonpositive net export into an LCOE-like number.

The second purpose is to connect uncertainty and engineering decisions to the same explicit model inputs. Reliability assumptions, scenario weights, and experiment likelihoods must be visible and reviewable.

## Paradigm shifts

1. **From peak gain to boundary-complete accounting.** Report successful-event target gain and expected target gain per attempted event separately. Charge driver, target-factory and process electricity for failed attempts.
2. **From nominal availability to reliability evidence.** Keep mission reliability, operational availability, repairable RAMI simulations and common-cause assumptions distinct.
3. **From point estimates to joint scenarios.** Preserve dependencies between uncertain inputs using weighted joint scenarios; do not assume independence without evidence.
4. **From single-experiment choice to decision value.** Evaluate experiments by expected change in the best decision, after diagnostic outcomes and experiment cost.
5. **From digital twins to evidence twins.** Each promoted engineering claim should identify configuration, input data, calibration, uncertainty, validation domain and independent evidence.
6. **From physics-only optimization to whole-plant service.** Ultimately optimize reliable net electricity and useful heat over lifecycle cost, downtime, component life, fuel-cycle constraints and replacement logistics.

## Mathematical boundaries

For a pulsed concept with attempt rate r, operating hours H, uptime fraction u, success probability p, successful-event fusion yield Y, thermal capture fraction c, thermal-to-electric efficiency eta_t, grid export efficiency eta_g, target energy E_t, driver wall-plug efficiency eta_d, target-factory electricity F, other per-attempt process electricity O, online auxiliary load A_on, and offline auxiliary load A_off:

- attempts/year = r × 3600 × H × u
- expected successful events = attempts × p
- grid-delivered generation (MWh) = attempts × p × Y × c × eta_t × eta_g / 3600
- driver electricity (MWh) = attempts × E_t / eta_d / 3600
- target/process electricity (MWh) = attempts × (F + O) / 1000, where F and O are kWh per attempt
- online auxiliary electricity (MWh) = A_on × H × u
- offline auxiliary electricity (MWh) = A_off × H × (1-u)
- net export = grid-delivered generation minus all listed electric consumption.

This is an explicit partial plant boundary. Unmodelled loads remain omitted and must not be silently assumed to be zero in an actual plant claim.

## Reliability

The two-channel beta-factor routine is a non-repairable mission-reliability screen only. It splits component failure intensity into independent and common-cause contributions. Repair, latent failure, staggered proof testing, repair-resource constraints, time-varying hazards and higher-order CCF are outside this function.

Never use a mission reliability result as an operating availability result.

## Uncertainty

Weighted scenarios produce mean net export, probability of positive export, nearest-rank P05/P50/P95 and weighted lower-tail CVaR05. Joint scenario construction is caller-owned; known correlations must be preserved.

## EVSI

The finite-state EVSI routine calculates the prior-optimal action, computes outcome probabilities, updates state probabilities by Bayes' rule, selects the best action for each outcome, calculates expected post-experiment utility, subtracts experiment cost, and reports net EVSI per facility-hour.

A zero-probability outcome is retained for auditability but has no decision weight.

## Benchmarks

Initial acceptance ambitions:
- No false acceptance of invalid numerical inputs.
- No LCOE-like quotient for nonpositive net export.
- Failed attempts must be charged driver and target-factory electricity.
- Weighted scenarios must preserve declared weights.
- CCF beta boundaries must reproduce independent and fully shared limiting cases.
- EVSI must reproduce exact small finite-state decision cases.
- Any model promoted beyond screening must be validated against public experimental or test-stand data with declared uncertainty.

## External alignment and research gaps

The DOE Fusion Science & Technology Roadmap identifies the absence of validated end-to-end plant models; the need to integrate RAMI with design; unproven remote maintenance at plant cadence; under-specified replaceable-component interfaces; and insufficiently validated plant-wide diagnostics and controls. This prototype addresses only a small, explicit subset: energy-boundary accounting, simple reliability screening, scenario uncertainty and finite-state decision value.

A 2026 Fusion Engineering and Design paper proposes an availability-centric Q-metrics framework and an Engineering Burden Index. This is an important external comparator. We do not claim novelty for the general idea of combining plasma performance with availability. The contribution to test is reproducible input-level linkage between energy boundaries, scenario uncertainty, transparent failure assumptions and action-changing experiment value.

## Next gates

1. Execute this crate in the repository's pinned Rust 1.96.0 environment.
2. Add mutation tests for energy-boundary omissions and probability corruption.
3. Add a documented multi-component CCF method before higher-order use.
4. Add repairable discrete-event RAMI with spare inventories, imperfect repair, maintenance crews and common-cause shocks.
5. Add correlated, seeded uncertainty propagation with reproducible random streams and confidence intervals.
6. Add validated public experimental datasets and holdout protocol.
7. Extend to thermal conversion, fuel-cycle closure, target factory, waste heat, grid services and lifetime replacement economics.

Passing this crate's tests does not validate a physical fusion system or establish commercial performance.

## References

- U.S. DOE, Fusion Science & Technology Roadmap, finalized June 9, 2026: https://www.energy.gov/articles/energy-department-releases-finalized-fusion-science-and-technology-roadmap-accelerate
- U.S. DOE, Accelerating Delivery of Fusion Energy, updated November 13, 2026: https://www.energy.gov/undersecretaryforscience/genesis-mission/accelerating-delivery-fusion-energy
- Fusion Engineering and Design (September 2026), An availability-centric Q-metrics framework for assessing fusion power-plant engineering viability, DOI: 10.1016/j.fusengdes.2026.115874
- Fusion Engineering and Design (October 2026), Auditable evidence packages for fusion licensability in maintenance and hot cell operations, DOI: 10.1016/j.fusengdes.2026.115954
