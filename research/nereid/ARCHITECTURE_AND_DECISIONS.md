# NEREID architecture and decisions

## System boundary

- **HAVEN:** independently seaworthy, ocean-going residential vessel.
- **AETHER:** hybrid lighter-than-air aircraft / airborne residence and modular mission carrier. First-generation operations use prepared sites and mooring infrastructure.
- **SWIFT-U:** uncrewed carrier-compatible VTOL demonstrator.
- **SWIFT-4:** later crewed local aircraft, contingent on a separate aircraft development and certification programme.
- **SKYPORT:** prepared-site, mooring, transfer, charging and maintenance infrastructure.

AETHER is not assumed to be a blue-water vessel. Water landing is a separate research capability, not a prerequisite for the first generation. HAVEN owns the ocean-going mission.

## Architecture decision records

### ADR-001 — Separate ocean and airborne platforms
**Decision:** HAVEN is the ship; AETHER is the aircraft. They share mission data, service standards and selected modular interfaces, not a rigid in-motion connection.

**Reason:** Avoid forcing an airship to meet blue-water vessel requirements and avoid forcing the vessel to carry the full flight vehicle.

### ADR-002 — Prepared-site first
**Decision:** First-generation AETHER operates from qualified prepared sites with mooring / ground-handling procedures. Crew-carrying airborne VTOL launch and recovery is excluded from the baseline.

**Reason:** Aircraft retention, release and recovery introduce high-consequence relative-motion and aerodynamic interactions. Prove ground handling and uncrewed functions first.

### ADR-003 — SWIFT-U before crewed SWIFT
**Decision:** Begin with an uncrewed lift-plus-cruise demonstrator to validate storage, handling, connectors, energy servicing and recovery. Compare lift-plus-cruise, tilt-prop and compound-helicopter architectures for later generations.

### ADR-004 — Correct static-support definition
Let:
- (m_d) = dry vehicle mass, excluding lifting gas;
- (ho_a) = ambient moist-air density;
- (ho_g) = cell gas mixture density;
- (V_g) = lifting-gas volume.

Net aerostatic support of dry mass is:

`m_support = (rho_a - rho_g) * V_g`

Static support fraction is:

`f_static = m_support / m_d`

Required volume for a target fraction is:

`V_g = f_static * m_d / (rho_a - rho_g)`

Residual static heaviness is:

`m_residual = m_d - m_support`

Gas mass is `rho_g * V_g` and gross mass is `m_d + gas_mass`.

Do **not** calculate residual heaviness as gross mass minus net support: that double-counts the gas mass.

- `f_static < 1`: positive residual weight; aerodynamic lift and/or landing supports carry the remaining weight.
- `f_static = 1`: neutral static buoyancy in the idealized still-air model.
- `f_static > 1`: free-lift tendency requiring an approved restraint/trim/operating solution.

### ADR-005 — Separate gas volume utilization from reserve
Envelope volume utilization, spare geometric capacity, free-lift target, operating reserve and uncertainty margin are different quantities. Do not apply a hidden gas-volume multiplier that changes the achieved support fraction.

### ADR-006 — Weather-normalized buoyancy
Humidity, pressure, ambient temperature, cell temperature, cell pressure and gas purity affect density and net support. The screening model includes these inputs; actual operations require calibrated sensors, gas-cell thermal/pressure modelling and flight-test correlation.

### ADR-007 — Evidence-governed digital twin
Every model requires declared scope, assumptions, validity limits, calibration data, independent validation data, uncertainty estimates and out-of-domain behaviour. A simulation output is not physical validation.

## Open decisions

- Rigid vs semi-rigid envelope and load path.
- Final mission profile and simultaneous payload/range/endurance point.
- Operating-empty mass and mass-growth allowance.
- Gas-cell geometry, materials, pressure and thermal management.
- Prepared-site handling, mooring, ground reactions and wind envelope.
- SWIFT architecture, battery, stowed geometry and certification category.
- HAVEN hull form, draft, resistance, seakeeping and task-specific comfort.
- Jurisdictions and certification basis for each platform.
