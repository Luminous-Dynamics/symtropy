# AURORA Expedition Architecture v0.1

**Owner:** AURORA-EXPEDITION-INTEGRATION-001 (#8188)  
**Status:** integration architecture proposal; not a flight design  
**Baseline date:** 2026-12-17

## Purpose

AURORA is a proposed 100-person multipurpose expedition spacecraft and distributed space-infrastructure system. This document defines a mission-level composition boundary. It does not create duplicate domain models or claim that the spacecraft is sized, feasible, built, tested or qualified.

The programme must make each subsystem independently useful, replaceable and evidence-bearing. A mission is accepted only when all mandatory services and dependencies are closed for the exact configuration and operating envelope.

## Architecture hypothesis

Use a distributed modular vehicle rather than a single monolithic pressure vessel:

1. **Habitation modules:** residential neighborhoods, private cabins, shared commons, gardens, recreation, medical, quiet/work spaces and refuge zones. Rotating artificial-gravity layouts remain competing research alternatives; no ring radius is frozen.
2. **Non-rotating logistics spine:** docking, crew transfer, cargo handling, communications, command, workshops, utility distribution and robotic berths.
3. **Stand-off power and propulsion modules:** separable power-generation, conversion, propulsion and radiator modules. Structural, radiation, thermal and plume interactions still require coupled analysis.
4. **Distributed vacuum harbor:** independently isolatable berths for snub craft, utility shuttles, cargo tugs and inspection drones. Human-accessible pressurized maintenance areas remain distinct from vacuum berths.
5. **External cargo and expansion interfaces:** standardized payload attachment and service interfaces; AULI is a semantic/configuration/evidence profile, not a competing physical docking connector.
6. **Industrial and repair infrastructure:** robotic inspection, access, removal, repair, manufacturing and post-repair requalification paths for designated replaceable units.
7. **Digital engineering and operations:** configuration-aware BIM/MBSE, analysis credibility, telemetry and evidence reconciliation.

## Mission profiles

The mission registry defines five distinct profiles:

- **M0:** uncrewed terrestrial servicing demonstrator using inert media only.
- **M1:** uncrewed orbital harbor pathfinder.
- **M2:** crewed 6–12 person precursor.
- **M3:** 100 people for 180 days, primary sizing case.
- **M4:** 100 people for 900 days, long-duration stress case.

M3 and M4 are resource and architecture study cases, not trajectory designs. Neither profile implies a closed life-support loop, available launch system, radiation solution, return capability or mission approval.

## Propulsion and power claim boundary

Chemical propulsion and qualified electric propulsion remain reference classes for trade studies. Fission-electric is a candidate power/propulsion architecture requiring a mission-specific mass, power, shielding, heat-rejection, reliability and launch analysis. Spark and Exodus remain experimental research paths and receive zero operational thrust or power credit in the baseline until their physical claims, scale, input power, thermal load, lifetime and independent validation are established.

No propellantless, fusion or other speculative performance is used to close M3 or M4.

## Life-support architecture

The baseline is a redundant, maintainable physicochemical ECLSS with stream-specific accounting and quality acceptance. Biological, electrochemical and advanced chemical recovery loops are independently isolatable augmentations. They do not receive sole crew-safety credit while unqualified.

Every resource stream records inlet mass, composition, state and source; process boundary and configuration; accepted product mass and quality; residuals and contaminants; electrical energy and thermal duty; consumables and maintenance; availability, repair and post-maintenance requalification.

Do not collapse water recovery, oxygen recovery, CO2 removal, food production and waste processing into a single closure percentage. The ECLSS supportability owner is Symtropy #4298 / draft PR #4301.

## Human habitation

Habitat BIM objects carry geometry, coordinate frame, occupancy, accessibility, circulation, egress, pressure/fire zone, environmental services, acoustics, lighting, privacy, social/recreation use, maintenance access and evidence state.

Trace applicable requirements against NASA-STD-3001 Volume 2 Revision F, dated 2026-07-14. Applicability and tailoring require a documented rationale. Artificial gravity is a separate human-factors research programme: kinematic calculations do not demonstrate medical efficacy or comfort.

## Interoperability policy

- Use applicable IDSS provisions for crew docking.
- Use relevant existing robotics, electrical power, data, thermal, payload and fluid-transfer standards for each declared interface class.
- Treat storable, cryogenic and high-pressure/supercritical fluid transfer as distinct service classes.
- AULI supplies canonical identities, interface semantics, versioning, conformance tests and evidence bindings. It maps to existing physical interface standards and must not silently redefine them.
- Unknown mandatory fields, unsupported units, precision loss, configuration mismatch and missing evidence fail closed.

## Service lifecycle

The canonical service chain is:

identify → authorize approach → approach → contact → soft capture → hard retention → verify utilities → authorize service → perform service → inspect → reconcile configuration → isolate → disconnect → release

A command is not an observation; contact is not retention; retention is not utility connection; utility connection is not service authorization; a completion receipt is not independent physical acceptance. Safe-hold and abort requests remain distinct from confirmed physical safe states.

## M0 demonstrator boundary

M0 is an uncrewed terrestrial bench. It uses a guarded fixture, inert fluid(s) chosen by the responsible safety engineer, independent force/torque and displacement/pose measurements, calibrated sensors, source/receiver mass accounting, leak/containment observation, inspection and emergency isolation. This document does not specify a generic safe pressure, test load or stored-energy limit. Those are hardware-specific safety-engineering decisions.

No hydrazine, hypergolic, LOX, cryogenic propellant, pressurant bottle, flight tank, crewed operation or operational actuation authority is in the M0 baseline.

## Evidence maturity

Each claim is separately classified as concept, software/synthetic, analytical, ground hardware, environmental/analogue, orbital demonstration or operational service. A schema test does not qualify hardware; a simulation does not prove physical behaviour; an orbital launch does not prove successful servicing; a single successful test does not establish reliability.

Each engineering model and result binds exact source/configuration digest, model version, context of use, assumptions, V&V evidence, measurement/calibration references, uncertainty, operating envelope, excluded phenomena and decision authority.

## Canonical owner composition

See AURORA_CANONICAL_OWNER_CROSSWALK_V0_1.md. AURORA owns mission-level requirements, profiles, dependency composition, verification matrix and mission-level evidence aggregation only. Subsystem owners retain their source models, test authority and technical boundaries.