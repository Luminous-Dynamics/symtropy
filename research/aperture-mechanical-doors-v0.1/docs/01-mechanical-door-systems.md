# Mechanical Door Systems — Product Architecture

## 1. System boundary

A door is not a leaf plus a hinge. The qualified object is the complete installed opening:

- moving leaf, furniture chassis or panel assembly;
- pivot/hinge, bearings, floor plate, head support and fasteners;
- structural substrate, frame, lintel, floor and anchorage;
- latches, handles, stops, seals and accessories;
- nearby walls, floor finishes, adjacent furniture and swept-volume clearance;
- operating environment, pressure difference, temperature, humidity and contamination;
- installation tolerance, adjustment and service condition.

The product, installed doorset and building-level outcome are separate evidence boundaries. A component datasheet cannot establish whole-assembly performance.

## 2. Product families

### GRACE-FS — free-swing mechanical movement

Purpose: a door that responds directly to the user's input without an automatic return force.

Design variables:
- side or centre pivot position;
- bearing and support arrangement;
- handle radius and grip geometry;
- leaf mass, centre of gravity and inertia;
- seal/latch drag and pressure sensitivity;
- hard stops, controlled hold positions where required, and pinch protection.

The desired experience is low and predictable movement demand, not the smallest possible measured force regardless of stability.

### GRACE-SC — controlled self-closing movement

Purpose: reliable return to a closed position with controlled speed and latch engagement.

Treat closer torque, closing speed, latch behaviour, back-check, hold-open and manual opening effort as separate observables. Do not use a manual-door operating-force classification with a self-closing device engaged where the referenced standard excludes that state.

### VEIL — concealed architectural door

Purpose: continuity of wall, cabinetry or panel surface while retaining a maintainable doorset.

Requirements:
- adjustable, inspectable and replaceable load path;
- defined shadow gap/reveal, measured at multiple points;
- access to bearings, fasteners and adjustment without demolition;
- allowance for substrate movement, leaf moisture movement and thermal expansion;
- no fragile finish or decorative trim used as a structural connection;
- latch and release interface that is usable from both sides as required.

### PASSAGE — furniture-integrated and bookcase doors

Purpose: a moving furniture assembly whose shelves, books, doors and decorative faces are part of the moving mass.

Requirements:
- a structural chassis distinct from replaceable decorative skins;
- measured empty and loaded mass and centre of gravity;
- payload position map and positive retention;
- shelf, book, glass and equipment retention during acceleration and stopping;
- floor/head anchorage and support reactions checked by a competent structural engineer;
- swept volume, pinch/shear gaps, collision zones and stop loads assessed;
- no assumption that a hinge's published capacity equals a safe loaded-bookcase assembly rating.

### KINETIC — transformable walls and partitions

Purpose: mechanically coordinated panels that change room connectivity. Start with a single-axis prototype and a bounded sequence. Add synchronization only after individual panel loads, pinch hazards, stop behaviour and manual recovery are qualified.

## 3. Proposed Aperture Kinematic Interface Profile (AKIP)

AKIP is an internal proposal, not an adopted standard or a claim of novelty.

1. **Structural datum:** defined floor, head and jamb coordinates, substrate properties and permitted attachment zones.
2. **Load interface:** allowable reactions and load path for the exact tested configuration.
3. **Kinematic interface:** pivot axis, offsets, degrees of freedom, opening envelope and stops.
4. **Motion module:** free-swing, controlled close, hold-position or damped variants.
5. **Leaf/chassis interface:** replaceable skin and furniture modules separated from the structural carrier.
6. **Seal/latch interface:** replaceable seals and hardware with declared compression/engagement ranges.
7. **Service interface:** tool access, adjustment travel, replacement steps and inspection criteria.
8. **Evidence interface:** configuration digest, drawings, calculations, test report, calibration, uncertainty and maintenance history.

No universal weight class is proposed for AKIP. Ratings remain specific to geometry, installation, substrate and tested complete assembly.

## 4. Mechanical architecture selection

| Architecture | Strengths | Main trade-offs |
|---|---|---|
| Side pivot | Large clear opening and conventional passage geometry | Larger pressure moment arm and asymmetric support loading |
| Centre pivot | Can reduce idealized uniform-pressure yaw torque; visually expressive | Reduced clear passage, two-sided sweep and different access constraints |
| Concealed butt hinges | Familiar, compact and easy to integrate | Large leaf mass may require multiple hinges and robust frame |
| Top/bottom pivot | Concealable, can carry heavy leaves | Floor/head structure and accurate alignment become critical |
| Sliding/pocket | No door-swing envelope in the room | Track, pocket, anti-lift and acoustic-seal trade-offs |
| Folding linkage | Wide opening from multiple panels | More joints, pinch points, synchronization and maintenance |

There is no universally superior mechanism. Choose by user movement, room geometry, load case, weather boundary, access requirements and service strategy.

## 5. Competitive interpretation

Current manufacturers already offer high-capacity concealed pivots, concealed hinges, hydraulic self-closing, free-swing movement, adjustable hardware and heavy bookcase-door case studies. These are established capabilities. Aperture must compete through complete-system evidence, configuration-specific design, maintainability and matched tests—not by claiming to invent hidden doors or heavy pivots.

## 6. Claim ceiling

This document is a design architecture. It does not establish structural adequacy, door capacity, accessibility compliance, burglary resistance, fire resistance, acoustic rating, weather performance, certification, or superiority over a named product.
