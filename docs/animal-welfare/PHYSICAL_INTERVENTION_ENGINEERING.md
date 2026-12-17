# Animal-centred physical intervention engineering

Status: engineering research protocol, 17 December 2026
Target repository: Luminous-Dynamics/symtropy
Scope: simulation and physical design; no animal-safe device certification is claimed.

## 1. Role boundary

Symtropy can evaluate whether a proposed physical intervention is mechanically and environmentally plausible. It cannot infer subjective experience from a physics simulation and cannot establish a welfare benefit without independent animal-based outcome evidence.

Separate four evidence classes:
1. simulated prediction;
2. bench-measured physical prototype;
3. supervised field feasibility;
4. independently assessed animal-welfare outcome.

Never promote one class into the next without the required validation.

## 2. Initial intervention domains

Prioritize passive, low-burden modifications:
- water trough access height, lip geometry, flow and capacity;
- ramps, gradients, surface traction and turning radius;
- flooring, bedding, pressure distribution and slip risk;
- shade geometry, solar exposure and radiant heat;
- shelter ventilation, temperature and humidity;
- accessible feeding and resting layouts;
- safe clearances for senior, juvenile or mobility-impaired animals.

Avoid autonomous animal-facing actuation in the first engineering milestone.

## 3. Physical model requirements

For each intervention, record:
- geometry and material properties;
- mass, loads and structural limits;
- friction/traction assumptions and measured range;
- thermal boundary conditions;
- fluid flow/capacity conditions where applicable;
- subject-size and mobility envelope;
- uncertainty and sensitivity of parameters;
- model version, solver and deterministic replay information.

Do not use a single "animal" proxy body. Define validated species and life-stage ranges and distinguish individual variation.

## 4. Simulation-to-reality gate

A simulation result is admissible for prototype design only when:
- boundary conditions are documented;
- model parameters are calibrated against physical measurements;
- numerical stability and conservation checks pass where relevant;
- uncertainty and sensitivity are reported;
- worst-case loads and failure modes are tested;
- independent review confirms that the model matches the intended physical system.

A prototype then requires bench testing and qualified review before supervised animal exposure.

## 5. Welfare and safety gate

Before any animal exposure:
- a qualified veterinarian/animal-welfare professional reviews the protocol;
- an independent ethics/welfare determination is obtained where required;
- stop conditions and rescue/removal procedures are documented;
- the intervention is reversible where feasible;
- monitoring burden is justified;
- adverse events are captured;
- no essential care is withheld for experimental control.

An engineering success (e.g. a ramp meets its stress limit) is not automatically a welfare success (e.g. an animal uses it comfortably).

## 6. Benchmarks

### Simulation and physical engineering
- geometry and dimensional error;
- load/deflection error;
- traction prediction error and safety margin;
- thermal model error across conditions;
- capacity/flow error;
- solver stability and deterministic replay;
- energy and material cost;
- repairability and field maintainability.

### Animal outcome
Use validated, species-appropriate animal-based measures selected with veterinary oversight. Report each welfare domain separately; material deterioration in any required domain blocks a positive overall claim.

## 7. First prototype study

Start with a non-animal bench fixture for a low-height access ramp and water trough:
- synthetic species-specific geometry envelope;
- load test and slip/traction bench test;
- water-flow and capacity test;
- cleaning and maintenance assessment;
- stress/failure simulation and bench comparison.

Only after engineering acceptance should a supervised, voluntary feasibility study be considered. Never force an animal to use the prototype.

## References

- Symtropy architecture and deterministic replay documentation.
- WOAH animal welfare standards: https://www.woah.org/en/what-we-do/animal-health-and-welfare/animal-welfare/development-of-animal-welfare-standards/
