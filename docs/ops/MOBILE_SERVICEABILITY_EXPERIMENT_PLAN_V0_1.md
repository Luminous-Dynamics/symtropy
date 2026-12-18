# Smartphone serviceability and enclosure experiment plan v0.1

**Status:** preregistration template for exploratory bench work. No physical prototype or result is claimed.

**Parent:** MOBILE-LIFECYCLE-001 / issue #8086.

## 1. Research questions

1. Can a frequently serviced battery be isolated from the primary electronics sealing boundary?
2. Which service architecture gives the best measured trade-off among service time, seal restoration, mass, structural stiffness, cost and induced damage?
3. Does additional modularity create unacceptable connector, antenna, thermal, EMI, gasket or assembly penalties?
4. Can independent repairers perform the defined battery service with comparable success to manufacturer technicians using the same tools, parts and instructions?
5. Which physical measurements are most decision-relevant before investing in a complete radio-enabled handset?

## 2. Candidate mechanical coupons

Build non-radio enclosure coupons first. Do not begin with a complete phone or battery pack.

| Candidate | Concept | Primary hypothesis |
|---|---|---|
| C0 | Conventional removable rear cover | Lowest architectural complexity and lowest service barrier |
| C1 | Localized battery hatch, electronics dry-core remains sealed | Frequent battery service need not disturb the electronics ingress boundary |
| C2 | Side-load battery cassette | Battery can be replaced with minimal disassembly, but connector and retention complexity may increase |
| C3 | Fully removable rear shell | Better whole-device access may increase gasket perimeter and reassembly sensitivity |

The battery itself should initially be represented by a dimensionally and thermally appropriate inert mass/thermal surrogate. Real cells, live battery packs and energized assemblies require separately approved battery-safety procedures and qualified facilities.

## 3. Frozen experimental factors

For every coupon, freeze:
- CAD revision, material and manufacturing process;
- fastener and torque specification;
- gasket material, cross-section, compression target and supplier lot;
- connector family, insertion force and cycle rating;
- assembly and inspection procedure;
- technician skill/experience classification;
- repair task start/end event definitions;
- ambient temperature and humidity;
- test equipment identity and calibration status;
- ingress exposure method and exact agreed conditions;
- drop fixture, height, orientation, substrate and impact location;
- specimen identity, manufacturing lot and prior exposure history.

Record every deviation before interpreting results. Do not treat nominally identical coupons from different lots as interchangeable without checking the process and metrology evidence.

## 4. Exploratory sample plan

Initial planning proposal:
- 4 architectures × 10 coupons per architecture;
- at least 3 manufacturing lots where the process allows it;
- 5 owner/novice and 5 trained-repairer task trials per architecture, using separate randomized assignment or a crossover protocol with order effects controlled;
- 25 open/close/service cycles per specimen as an exploratory ageing exposure;
- baseline and post-service ingress measurements on the exact same serialized specimen, with control specimens that do not undergo service.

This is a screening plan, not a reliability qualification. Ten units per architecture cannot support a strong low-failure-rate claim. A larger independent sample and a formal power/sample-size plan must be preregistered before confirmatory testing.

## 5. Test sequence

### Stage A — baseline characterization
1. Inspect dimensions, flatness, fasteners, gasket geometry and connector alignment.
2. Record mass and centre of gravity.
3. Record closure force, fastener torque and assembly time.
4. Perform a baseline ingress test under a declared method and agreed conditions.
5. Inspect and document any pre-existing defects.

### Stage B — serviceability
1. Give the repair actor the exact frozen instructions, tools and parts that would be made available in the intended product service tier.
2. Measure time to diagnose, isolate, open, remove, replace, close, inspect and functionally test separately.
3. Record all failed, aborted, blocked and unavailable-part attempts.
4. Record incorrect reassembly, stripped fasteners, damaged gaskets, connector wear, flex damage and tool damage.
5. Bind each attempt to a pre-frozen failure-class × repair-actor × region denominator plan and exact obligation-matrix digest.

### Stage C — cyclic service ageing
1. Repeat the exact open/close/battery-surrogate replacement procedure for 1, 5, 10 and 25 cycles.
2. Measure gasket compression set, closure force, fastener retention, connector insertion/removal force and dimensional drift at each checkpoint.
3. Preserve failed or interrupted cycles; do not restart the denominator after damage.
4. Photograph and retain dimensional/metrology evidence at every checkpoint.

### Stage D — post-service environmental integrity
1. Test each serialized coupon at the same declared ingress method and exposure used for its baseline.
2. Use separate specimens or an approved escalating exposure sequence where the test is destructive.
3. Report leakage, mass change, internal witness media, corrosion, insulation or electrical effects as appropriate to the surrogate.
4. A coupon result is not an IP rating for a production phone. IP claims require the applicable complete-enclosure procedure and competent laboratory.

### Stage E — mechanical and environmental conditioning
Only after Stage D and safety review:
- standardized drop/impact campaign;
- thermal cycling;
- humidity exposure;
- vibration where relevant;
- contamination/dust exposure;
- repeat service task and ingress test.

Do not mix exposure sequences between candidates unless the order is randomized or the order effect is explicitly measured.

## 6. Outcomes

Report separately:
- median, p90 and p95 active service time;
- total outage time including parts wait;
- successful functional restoration rate;
- secure restoration rate under the frozen obligation matrix;
- induced-damage frequency and severity;
- per-cycle gasket/closure/connector degradation;
- pre-service versus post-service ingress outcome;
- mass, stiffness and enclosure-volume penalties;
- manufacturing cost and assembly yield;
- part and tool availability;
- repair actor and experience-group differences.

Do not create one weighted score. Preserve the Pareto frontier and hard-gate failures.

## 7. Stop conditions

Stop the affected trial and quarantine the specimen when:
- a battery-safety concern appears;
- the enclosure or connector shows uncontrolled damage;
- electrical isolation or stored-energy state is uncertain;
- test equipment calibration is invalid;
- a required safety precondition is missing;
- the test method deviates from the frozen procedure.

A specimen with an unknown outcome must not be silently reused or counted as a pass.

## 8. Decision gates

Advance an architecture only when:
1. its service path is demonstrably faster or more accessible than the matched baseline, or provides another predeclared benefit;
2. repeated service does not produce an unacceptable ingress/mechanical degradation trend;
3. repair-induced damage and incorrect reassembly remain bounded;
4. mass, cost, connector and thermal penalties are measured rather than assumed;
5. the post-service assurance state can be evaluated per serialized unit.

Do not select the most modular design by default. The winner may be a localized battery hatch or a conventional rear cover if its whole-life outcomes are better.

## 9. Claim ceiling

This plan authorizes no physical testing by itself. Live lithium cells, energized devices, pressure/immersion tests and destructive impacts require qualified facilities, risk assessments and appropriate engineering approval. Exploratory coupon success is not proof of production-phone safety, ingress rating, durability, repairability class or regulatory conformity.
