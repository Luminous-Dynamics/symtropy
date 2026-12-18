---
title: GRO-Bench Maritime and Floating-Site Service Continuity Composition
version: 0.1
status: research-integration-proposal
owner: research/resilience/simulation
evidence_class: synthetic_scenario_composition
related:
  - GRO_SYNTHETIC_SCENARIO_CATALOG_V0_1.json
  - GRO_DECISION_ROBUSTNESS_AND_ADAPTIVE_PATHWAYS_EXPERIMENT_V0_1.md
---

# GRO-Bench Maritime and Floating-Site Service Continuity Composition V0.1

**Status:** Research and benchmark composition proposal. The scenario is synthetic. It is not a ship design, navigation model, port assessment, or claim of seaworthiness or emergency readiness.

## 1. Purpose

Add a floating-site / vessel-supported settlement archetype to GRO-Bench by composing existing Luminous work rather than creating a new maritime simulator, service scheduler, spatial evidence store or governance authority.

The question is deliberately narrow:

> Can a floating community or vessel-supported site preserve its declared essential services when shore power, communications, resupply and shared resource dependencies are disrupted?

The benchmark concerns service continuity, reserves, scheduling, evidence, authority and recovery. It does not need to model navigation, hull hydrodynamics, mooring loads, ship collision response, electrical transients or water-treatment physics to ask this question.

The scenario is registered as:

GRO-SYN-MARITIME-FLOATING-SERVICE-001

in the synthetic scenario catalog. It is a sixth scenario family; it is not yet included in the static decision oracle or the Rust viability transition fixture.

## 2. Existing owner boundaries to compose

### Symtropy — deterministic scenario execution

Reuse:
- ENG-SYNTH #1172: deterministic engineering scenario and replay substrate;
- ENG-SYNTH-CRED #1173: context-of-use model suitability and numerical-integrity gate;
- ENG-SYNTH-TWIN-001 #1467: engineering digital-twin rehearsal, projection and counterfactual boundary;
- MARITIME-SIM-001 #1612: deterministic maritime and floating-site scenario corpus.

The maritime issue explicitly defines a scenario corpus on the existing substrate, not a second runtime or another digital-twin authority. It requires unsupported physical semantics to remain Unsupported / Unknown rather than silently approximated.

Symtropy owns bounded deterministic execution, stable scenario identity, event schedules, synthetic trajectories, replay and run-health receipts. It does not decide whether the model is credible for a real vessel or authorize an operation.

### Symthaea — service scheduling and decision support

Reuse MARINE-RESOURCE-OPS-001 #11008 for shipboard flexible-load and service scheduling.

Its key research shift is important for GRO: schedule **delivered services**, not just aggregate kilowatts. A watermaker has quality acceptance, tank thresholds, startup/flush/preservation phases and maintenance state. Refrigeration has a thermal state and hard temperature limits. Safety, navigation and critical loads are not deferrable optimization variables.

GRO should consume a versioned service schedule / proposal receipt and evaluate its service outcomes. Symthaea remains advisory or shadow-mode; the scenario does not connect AI proposals to equipment actuators.

### Sol-Atlas — spatial and temporal evidence projection

Reuse MARITIME-ATLAS-001 #115 in sol-atlas-leptos. Its stated purpose is to display maritime evidence, coverage, uncertainty, version and freshness with a reversible path to the exact source snapshot and derivation.

It reuses the existing ATLAS-GEO-001 #65 geometry, ATLAS-EPI-002 provenance graph #54 and validation reports #59. GRO must not create another provenance graph or spatial trust score.

A renderer is read-only. Displaying a digest is not publisher authentication. CRS and vertical datum remain distinct. Missing or stale source evidence must remain unknown, not be styled as safe or clear.

### Mycelix — authority, consent and logistics records

Reuse existing Mycelix identity, governance, logistics and resource-coordination owners, including LOG-COMMONS-S0-001 #4901 where its current contract is applicable.

Mycelix may own authorized scheduling acceptance, custody, resource allocation records, work-order lifecycle, participant consent and coordination receipts. It does not own physical truth, service quality, engineering-model credibility or emergency operating authority by implication.

A schedule suggestion is not an accepted commitment. A message-delivery receipt is not proof of incident truth or completed response.

## 3. System boundary

The scenario contains abstract service/resource state only:

- shore-power availability and declared capacity;
- onboard energy reserve and critical-load requirements;
- potable-water inventory and independently qualified delivered-water records;
- cold-chain service and measured temperature envelope;
- healthcare / emergency service continuity;
- communications availability and local fallback state;
- resupply delay and inventory obligations;
- crew/resident service groups and service-demand boundaries;
- authorized schedule or resource-allocation proposals;
- evidence freshness, uncertainty and claim ceiling.

These are synthetic variables until bound to an actual vessel/site dataset and independent measurement protocol.

### Supported, externally supplied and unsupported quantities

| Quantity or process | GRO/Symtropy treatment |
|---|---|
| Abstract service capacity, inventory and reserve state | Synthetic state-machine / resource accounting |
| Declared service contracts, deadlines and deferrability | Typed input from the service owner |
| Energy supply/load time series | Use declared synthetic or independently qualified inputs; no implicit electrical solver claim |
| Water production quantity and quality | Consume independently qualified output and sample evidence; no invented treatment model |
| Cold-chain temperature state | Consume measured or declared synthetic time series; no food-safety claim from the simulator |
| Shore communications availability | Abstract availability / partition event |
| Supply-chain and port resupply | Abstract inventory, lead time and authorization state |
| Weather / sea-state effects | External qualified model input or Unsupported / Unknown |
| Hull response, wave loads, mooring, collision, navigation | Outside this scenario's claim scope |
| Electrical power quality / transient stability | External qualified electrical model or Unsupported / Unknown |
| Physical water treatment / potable-water certification | External qualified process and laboratory evidence |

The MARITIME-SIM-001 issue explicitly warns against silently improvising forces, drag, wave response, currents, collision loads, mooring, structural deformation, fluid flow, thermal hydraulics or power-quality physics with a rigid-body kernel. GRO preserves that boundary.

## 4. Scenario sequence

The initial scenario catalog uses this abstract disruption sequence:

1. Shore power becomes unavailable.
2. Potable-water supply or production is constrained.
3. Communications are partitioned.
4. A shared backup resource or supplier fails as a common cause.
5. Port resupply or an authorized service handoff is delayed.
6. Recovery is proposed, delivered and independently verified.

The timing, magnitude and event ordering are frozen synthetic inputs. They are not real-world forecasts or maritime operating guidance.

## 5. Essential-service contracts

Every service request has:
- service ID and version;
- required output, quantity and unit;
- service boundary and measurement method;
- earliest/latest delivery window;
- required energy / resource envelope;
- prerequisites and state variables;
- minimum on/off time or process phases where relevant;
- quality / acceptance criteria;
- deferrability class and authorized deferral rules;
- affected population or service group;
- consequence of non-delivery;
- owner and authority for schedule acceptance.

The initial service classes are:

| Class | Examples | Benchmark treatment |
|---|---|---|
| Non-deferrable critical | Navigation / steering, critical communications, safety equipment, fire/flood monitoring, essential ventilation and medical-critical loads | Hard constraints; not shed by an optimizer |
| Thermal protection | Refrigeration, cold chain, battery/electronics thermal protection | Shift only within qualified thermal bounds |
| Potable water | Watermaker production, water storage, product quality and sampling | Credit only qualified output at declared boundary |
| Domestic thermal services | Hot water, cooking support and comfort HVAC | Flexible only inside declared health / occupancy limits |
| Workshop / utility | Tool charging, non-critical workshop and discretionary computation | Deferrable only under accepted schedule rules |
| Resupply / logistics | Port service, spare parts, supplies, medicine | Requires source, custody and authorized acceptance |

A physical output earns no service credit merely because a pump, generator or scheduler reports completion. The output must satisfy its independently declared measurement and quality boundary.

## 6. Benchmark baselines

Compare the same service requests, mission profile, resource budget, forecast information, service floors and disturbance cases:

1. Status quo / no additional intervention.
2. Static critical-service priority policy.
3. Greedy energy minimization baseline, with all hard service constraints enforced.
4. Reserve-aware rule-based scheduling.
5. Constrained receding-horizon / model-predictive scheduling only where the state and forecast models are qualified.
6. Symthaea advisory / decision-focused sensing and scheduling proposal, with no actuation authority.
7. Robust service-retention policy that must preserve hard constraints across the registered structural models.

Do not compare methods with different service demand, model access, resource budgets or action privileges. A policy does not win by reducing the required-service denominator or deferring an unserved service beyond the measurement window.

## 7. Metrics

Report a vector, not a single opaque energy-efficiency score:

- critical-service floor breach count and duration;
- verified potable-water output at the declared service boundary;
- cold-chain duration outside its declared band;
- critical-load availability and unserved critical energy;
- energy and water reserve depletion;
- deferrable-service backlog, delay and eventual completion;
- service coverage by resident/crew group;
- time to service restoration and time to independent verification;
- communications warning delivery and acknowledgement latency;
- common-cause failure rate;
- maintenance, consumable and lifecycle cost;
- worst-model decision regret and robust viability disposition;
- unsupported or incomplete physical-model inputs.

Expected-value and CVaR metrics require a qualified probability basis. If the energy or weather uncertainty is only a finite structural model set, report model-wise results and robust criteria instead.

## 8. Adversarial and negative controls

Include at least:
- shore-power failure plus shared reserve failure;
- onboard reserve and shore reserve relying on the same supplier or service;
- communications loss causing an attempted authority expansion;
- service scheduler proposing to shed a non-deferrable critical load;
- participant schedule proposal counted as accepted without consent;
- watermaker output counted despite missing or off-spec quality result;
- cold-chain service marked delivered despite missing temperature evidence;
- stale energy meter / incorrect unit or time base;
- resupply work order closed without physical receipt or custody confirmation;
- aggregate energy savings masking a protected group's service shortfall;
- an unsupported weather / sea-state calculation silently replaced with a guessed coefficient;
- a renderer or model projection changing a canonical evidence or approval state.

Expected dispositions are reject, incomplete, abstain, escalate or pass only within the stated claim ceiling. All failed and unknown cases remain in the denominator.

## 9. Integration receipts

The composition should emit typed, versioned references rather than copy data between projects:

- Symtropy scenario/run receipt and capability/unsupported-semantics report;
- Symthaea service-scheduling and decision proposal receipt;
- independent service-measurement / quality evidence references;
- Sol-Atlas spatial / temporal projection and source lineage references;
- Mycelix authorization, consent, custody and schedule acceptance receipts;
- GRO benchmark evaluation receipt binding all of the above and its claim ceiling.

No component can silently promote another component's result. The benchmark evaluator is not an evidence authority or actuator.

## 10. Acceptance gates

**S0 — synthetic contract:** all scenario IDs, service contracts, model profiles, action sets, disturbance schedules and expected dispositions are frozen and replayable.

**S1 — semantic integrity:** zero unauthorized critical-load shed, zero false service-complete claims, zero water-quality credit without qualified evidence, zero authority expansion during communications partition, and zero unsupported physics silently treated as modeled.

**S2 — matched decision comparison:** at equal information and lifecycle-resource budgets, publish service-retention, delay, cost, reserve use, worst-group outcomes and model-wise regret against the strongest baseline.

**S3 — independent evidence integration:** exact source versions, calibrations, measurement boundaries and data rights are verified by the relevant owners.

**S4 — field exercise:** only under vessel/operator, port and relevant authority approval, independent measurement and professional review. This does not follow from synthetic or deterministic replay.

## 11. Safety, privacy and non-goals

This scenario is civilian service continuity and resilience research. It does not provide navigation, collision avoidance, operational route advice, security response, interception, armed response, vessel control, equipment control or port access authority.

No real vessel or port layouts, protective sensor placements, specific security weaknesses, or sensitive crew/resident data belong in the public synthetic fixture.

The vessel master, qualified crew, vessel operator, port/facility operator, flag/port/coastal authorities and authorized rescue services retain their respective responsibilities. Local physical safety must remain effective without cloud, Mycelix, Symthaea or network connectivity.

## 12. Related Luminous source work

- Symtropy MARITIME-SIM-001 #1612: https://github.com/Luminous-Dynamics/symtropy/issues/1612
- Symtropy ENG-SYNTH #1172: https://github.com/Luminous-Dynamics/symtropy/issues/1172
- Symtropy ENG-SYNTH-CRED #1173: https://github.com/Luminous-Dynamics/symtropy/issues/1173
- Symtropy ENG-SYNTH-TWIN-001 #1467: https://github.com/Luminous-Dynamics/symtropy/issues/1467
- Symthaea MARINE-RESOURCE-OPS-001 #11008: https://github.com/Luminous-Dynamics/symthaea/issues/11008
- Sol Atlas MARITIME-ATLAS-001 #115: https://github.com/Luminous-Dynamics/sol-atlas-leptos/issues/115
- Mycelix LOG-COMMONS-S0-001 #4901: https://github.com/Luminous-Dynamics/mycelix/issues/4901

**Final claim ceiling:** a passing synthetic scenario establishes only that the declared service, authority, evidence and policy semantics are handled correctly for the frozen test corpus. It does not establish a vessel's seaworthiness, navigation safety, actual energy or water autonomy, maritime security, regulatory compliance, crew safety or emergency readiness.
