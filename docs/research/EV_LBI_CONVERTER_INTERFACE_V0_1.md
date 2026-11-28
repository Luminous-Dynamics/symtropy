# Luminous Body Interface (LBI) — converter qualification contract v0.1

**Status:** proposed interface-control and qualification contract; no hardware interface approved  
**Date:** 28 November 2026  
**Tracking:** #7946; LC-02 package #7892; cargo mission benchmark #7941

## 1. Design principle

A commercial vehicle is not modular merely because it has a chassis cab and accessory connector. Each body conversion must be independently identifiable, load-accounted, energy-metered, serviceable and qualified against the exact chassis/body/software configuration.

LBI is a proposed cross-domain contract. It does not yet define production connector pinouts, bus messages, structural ratings or electrical allocations. Those values must be derived from final vehicle design, supplier capability, safety analysis and applicable regulation.

## 2. Vehicle authority boundary

The base vehicle retains exclusive authority for:
- propulsion torque and torque arbitration;
- service and parking braking;
- steering;
- stability control and vehicle motion limits;
- HV contactor and isolation management;
- crash response, occupant protection and emergency safe state.

The converter may request only explicitly allocated, vehicle-mediated functions. It must never directly bypass safety controllers or issue undocumented actuation commands. A body ECU failure or communication loss must not disable core road-safety functions.

## 3. Interface domains

### 3.1 Mechanical
Define a datum coordinate frame and controlled interface drawing containing:
- body mounting coordinates and permitted fasteners;
- fastener grade, torque, locking method and inspection witness;
- allowable vertical, lateral, longitudinal and torsional loads;
- body mass and three-axis CG envelope;
- mount loads under static, braking, cornering, road shock, fatigue, towing and PTO cases;
- prohibited drilling/welding/heat-affected zones;
- clearance to battery tray, HV routes, crash structures, restraints, cooling, brake and steering systems;
- lifting, body-removal and battery-removal access.

No approval may be inferred from nominal chassis payload alone.

### 3.2 Mass properties
Each finished conversion must provide:
- complete body/equipment mass ledger with measured/supplier/estimated status;
- front/rear and left/right axle loads;
- longitudinal/lateral/vertical CG;
- empty, driver/occupants, rated cargo and worst-case asymmetric load cases;
- GVM, each axle, wheel, tyre, suspension, brake and frame margin;
- loading and tie-down procedure with approved payload distribution.

A GVM pass cannot mask an axle, tyre or wheel overload. A body configuration hash binds the approval to its exact serial and hardware revision.

### 3.3 Electrical power
Define separate protected 12 V and/or 48 V supplies with:
- continuous, transient and inrush power allocations;
- connector keying, current ratings, fuse/breaker protection and harness routing;
- ground/bonding, EMC, ingress and thermal derating;
- reverse polarity, short circuit, overcurrent, overtemperature and disconnect response;
- sleep/standby budgets and quiescent-current limits.

Any high-voltage interface for refrigeration, pumps or PTO is a separate safety case. It requires controlled interlock, isolation, connector, pre-charge/discharge, fault-current, crash and service rules; it is not an extension of the low-voltage converter interface.

### 3.4 Energy and thermal accounting
Measure independently:
- traction;
- cabin HVAC;
- cargo thermal/refrigeration;
- liftgate/PTO/hydraulics;
- body auxiliary;
- standby.

Meter identity, calibration validity, sample frequency, time basis, sign convention, measurement boundary and uncertainty are part of the as-built configuration. AC charger input and depot meter energy remain distinct external boundaries.

For refrigerated bodies, define cargo setpoint and allowable envelope, thermal mass, insulation, door events, ambient, compressor/fan/defrost energy, pre-cooling and thermal-storage state. Evaluate compliant tonne-hours and temperature excursions in addition to kWh.

### 3.5 Control, communications and cybersecurity
The interface-control document must define:
- CAN FD or automotive Ethernet signal catalogue and version;
- producer/consumer, ownership, scaling, units, valid range and update rate;
- heartbeat, timeout, stale-data and invalid-value semantics;
- diagnostic identifiers and failure states;
- authenticated body identity and approved vehicle/body pairing;
- signed configuration manifest and firmware/software identities;
- update, rollback, key rotation and revocation procedures.

Cybersecurity/software-update requirements must be mapped against the actual vehicle category and destination market. Protocol conformance alone does not establish the safety of an actuator or converter function.

### 3.6 Service and circularity
Specify:
- high-voltage isolation and lockout/tagout steps;
- body removal and reinstallation sequence;
- access to pack, e-axle, cooling and service disconnect;
- inspection, fastener replacement and post-installation checks;
- replaceable-unit granularity, repair times and required tooling;
- component, material, serial and service-history identity;
- damage, refurbishment and end-of-life disposition.

## 4. Configuration manifest

The approved conversion record binds:
- chassis serial and base vehicle configuration digest;
- body model, serial, revision and converter identity;
- CAD/drawing revision and interface-control revision;
- mass ledger, CG and load-envelope artifact digests;
- electrical/thermal/control specification revisions;
- ECU firmware/software, signal database and security state;
- installation torque/witness evidence;
- inspection and test results;
- regulatory approval references and expiry/requalification conditions.

Any material hardware, software, body, mass, mounting, wiring or load-envelope change invalidates the prior configuration approval until impact analysis and required requalification are complete.

## 5. Qualification stages

1. **Paper/interface review:** drawings, requirements, allocation, safety ownership and prohibited-zone review.
2. **Bench electrical test:** protection, inrush, disconnect, EMC pre-compliance, sleep and fault injection.
3. **Static configuration test:** calibrated scales, axle pads, CG, mount loads and inspection.
4. **Environmental/durability test:** temperature, ingress, vibration, corrosion, fatigue and representative road inputs.
5. **Hardware-in-loop:** communication loss, invalid values, ECU restart, unauthorized requests, update/rollback and safe-state verification.
6. **Vehicle route test:** body energy, cargo mission, dynamic handling/braking and operational service.
7. **As-built verification:** identity, digest, installation evidence and applicable regulatory approval.

## 6. Frozen negative controls

- total mass passes but one axle or tyre fails;
- body mass/CG changes without a new signed manifest;
- over-limit body power request;
- HVIL or isolation inconsistency;
- converter sends unauthorized traction/brake/steering request;
- stale or corrupted body telemetry is treated as valid;
- comms loss creates unsafe base-vehicle state;
- refrigeration energy is omitted or double counted;
- service disconnect fails or post-service configuration identity remains stale;
- battery removal is obstructed by a body not included in the approved service procedure.

Every safety-critical negative control must fail closed with a diagnostic reason. Weighted scores cannot compensate for a hard failure.

## 7. Promotion gates and targets

Proposed qualification targets:
- 100% exact chassis/body/software identity binding;
- 100% authored interface hard-fault detection;
- zero converter-originated bypass to safety-critical actuation;
- zero axle/GVM/tyre limit exceedances in qualified configurations;
- independent metering of every required energy domain;
- reproducible as-built installation and post-service verification.

These are contract targets, not evidence of implementation or physical performance.

## 8. Scope boundary

LBI v0.1 is not a finalized connector standard, production interface, type approval, homologation, or converter authorization. Exact mount loads, power limits, messages, safe-state behaviour and test acceptance values remain design inputs to be established and independently verified.
