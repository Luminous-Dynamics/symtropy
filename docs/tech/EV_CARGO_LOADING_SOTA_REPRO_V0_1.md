# EV / Truck 3D Cargo Loading — 2026 SOTA Reproduction Contract v0.1

**Status:** benchmark specification and source audit; no ILP, solver or external dataset reproduction claimed  
**Date:** 17 December 2026  
**Owners:** #6147 (generic loading / routing optimizer), #8201 (paper and dataset reproduction), #8008 (EV geometry/state evidence), #7950 (EV adapter)

## 1. Purpose

Establish a source-faithful and reproducible comparison against the October 2026 *Computers & Operations Research* integrated pallet selection and truck loading model. Keep the literature reproduction separate from subsequent EV-specific and multi-drop extensions.

This contract is not an optimizer. It prevents us from accidentally claiming to outperform the state of the art by changing the instance, objective, constraints, compute budget or evidence boundary.

## 2. Primary 2026 paper

Giménez-Palacios, Iván; Alonso Martínez, María Teresa; Álvarez-Valdés Olaguíbel, Ramón; Parreño Torres, Francisco. “Integrated optimization of pallet selection and truck loading with multiple pallet sizes under axle weight and stability constraints.” *Computers & Operations Research*, Volume 194, October 2026, article 107572. DOI: https://doi.org/10.1016/j.cor.2026.107572.

Official sources:
- ScienceDirect: https://www.sciencedirect.com/science/article/pii/S0305054826001905
- TRB record: https://trid.trb.org/View/2712817
- External real instance repository: https://github.com/ivangipa/real_truck_loading_instances

### 2.1 What the paper optimizes

Two coupled stages:
1. Build pallets from product boxes by product and pallet type, selecting layers and box orientation that maximize the boxes placed.
2. Place pallet types in a discretized truck floor grid while maximizing loaded product volume, subject to total weight, front/rear axle limits, non-overlap and simplified support/stability conditions.

The published formulation includes:
- up to four pallet types;
- product supply and product-specific dimensions/weights;
- pallet tare/mass and pallet dimensions;
- vehicle cargo length/width/height;
- maximum vehicle cargo mass;
- front and rear axle load limits;
- fixed orientation of pallets inside the truck;
- product-box orientation alternatives when constructing pallet layers;
- non-overlap of pallet floor rectangles;
- longitudinal support by the front wall or a pallet in front;
- transverse support of outermost pallets by a central pallet in configurations with more than two positions across.

The paper states that these stability constraints are simplified operational support rules. It does not compute full restraint forces, friction, lashing vectors, acceleration load cases, structural anchor strength, suspension compliance, individual wheel loads or vehicle dynamic response.

### 2.2 Published vehicle and pallet envelope

The 300 instance set uses very similar heavy truck configurations:
- truck cargo length: 14,630–16,015 mm;
- width: 2,489–2,572 mm;
- height: 2,591–2,743 mm;
- maximum load: 20,139.5–23,223.9 kg;
- front axle location in the paper's cabin reference: 914 mm;
- rear axle location in the paper's cabin reference: 10,668–12,369 mm.

Four pallet types:
- American: 1,000 × 1,200 mm;
- half-American: 1,000 × 600 mm;
- Euro: 800 × 1,200 mm;
- half-Euro: 800 × 600 mm.

The two source groups have identical product dimensions and volumes; their product weights differ (light vs heavy). **These are 15–23 tonne truck instances, not LC-02 van instances.** They are algorithmic reference cases only and must not be presented as a direct vehicle-segment specification comparison.

### 2.3 Published compute environment

The paper reports:
- Oracle Linux Server 9.4;
- Intel Xeon CPU E5-2660 v4 at 2.00 GHz;
- one thread;
- 16 GB RAM;
- Gurobi Optimizer 13.0.0;
- default run limit of 3,600 seconds, with separate 300-second comparisons.

A reproduction must capture exact hardware/VM identity, solver edition/build, model export, thread count, RAM cap, time limit, MIP tolerances, seed, and whether preprocessing time is included. A solver time from a different machine or multi-thread configuration is not a matched reproduction.

## 3. Published results — table-specific, not interchangeable

### 3.1 Basic Initial Model (BIM), Table 2

The paper reports for the Basic Initial Model:
- mean relative gap: 27.3%;
- 36 optimal solutions;
- mean solve time: 2,783 seconds;
- from 8 product types onward, all displayed cohorts hit the 3,600-second limit.

These figures are specifically from Table 2 / Basic Initial Model. They are not the final Weighted Initial Model, not an average over every variant and not a universal statement that the paper's approach has a 27.3% gap.

### 3.2 Full model and simplified models

The paper compares:
- Initial Model (IM): multiple pallet types and product mixtures, with total weight, axle and support constraints;
- Weighted Initial Model (WIM): adds weight constraints;
- Single-Pallet-Type Models (SPTM): each restricted to one chosen pallet type;
- Best-Pallet-Type Model (BPTM): lets the model choose one pallet type;
- Homogeneous Pallets Model (HPM): limits pallet composition to one product type per pallet.

The paper finds the full multiple-pallet model has the best overall volume utilization, while BPTM is a competitive lower-complexity alternative. It also reports that reducing the time limit from 3,600 to 300 seconds produces only small volume differences for the tested comparisons. The benchmark must extract the exact model/table and light/heavy rows before using a numeric result.

### 3.3 Homogeneous pallet trade-off, Table 10

The paper reports average IM-to-HPM volume differences of:
- light instances: 4.12%;
- heavy instances: 0.78%.

The corresponding reported HPM gaps are 4.97% (light) and 1.02% (heavy). These are table-specific model comparisons, not general market predictions.

### 3.4 What the paper leaves open

The authors identify multiple-drop loading as future work. The route sequence must not only determine which customer receives which items; it also changes what remains on board, cargo accessibility and later mass distribution.

The paper's simplified pallet adjacency is not proof of compliant restraint or dynamic stability. This gap is an engineering opportunity, but only with a correctly bounded and independently qualified extension.

## 4. External instance repository and data rights

The paper links:
https://github.com/ivangipa/real_truck_loading_instances

The public GitHub repository metadata was checked on 17 December 2026:
- 150 files in the light directory;
- 150 files in the heavy directory;
- 300 instances total;
- GitHub API reports no declared repository licence (license is null);
- repository last push observed in June 2026.

The README's format summary describes one truck type, four pallet types and product records for up to 15 product types. However, sampled CSV product rows contain more trailing values than the README's compact field description. Those trailing columns must not be interpreted by guesswork.

**Data rights rule:** public visibility is not a redistribution licence. Do not vendor, commit, mirror or redistribute the raw 300 CSVs or derived normalized copies in Symtropy until a suitable licence or written permission is established. An adapter can accept a user-supplied local path, pin the upstream repository commit and record each file SHA-256 and acquisition receipt, but the benchmark repository should contain only independently authored synthetic fixtures while rights remain unresolved.



## 9. Upstream source pin and format audit — 17 December 2026

The authors' repository was pinned to:
- repository: https://github.com/ivangipa/real_truck_loading_instances
- branch: main
- commit: a90cae3e04b1d136d7e64bb0dc8b59c4923205c6
- commit message: "Instances"
- commit timestamp: 15 June 2026, 14:49:15 UTC
- GitHub metadata: no declared licence (license null), last pushed 15 June 2026.

The GitHub tree was enumerated at that exact commit:
- light/: inst3d_0.csv through inst3d_149.csv, 150 files, no missing IDs in 0..149;
- heavy/: inst3d_0.csv through inst3d_149.csv, 150 files, no missing IDs in 0..149.

Representative raw rows were inspected at the pinned commit:
- light/inst3d_0.csv;
- light/inst3d_142.csv;
- heavy/inst3d_142.csv;
- repository README.

### Observed mismatch requiring resolution

The README documents:
- truck row: ID plus W, L, H, Q, two axle positions and two axle limits;
- pallet row: ID plus w, l, h and q;
- product row: ID plus quantity, three dimensions, weight and three rotation flags.

The pinned sample rows do not fully match the README's stated column counts:
- sample pallet records contain six numeric values including ID (one more than the compact README description);
- sample product records contain twelve numeric values including ID (three more than the compact README description).

The extra columns must be mapped to the paper's notation or documented as source-format extensions before parser implementation. The parser must retain raw tokens and reject unknown column counts; it must not ignore extra flags, silently shift values or guess orientation semantics.

The truck records, by contrast, match the nine-value row described by the README (ID, W, L, H, Q, delta_1, delta_2, Q_1, Q_2).

### Acquisition provenance requirements

Because the source repo has no declared redistribution licence, a local acquisition workflow must:
1. record the user's acquisition timestamp and upstream commit;
2. record exact upstream relative path and Git blob identifier for each fetched source file;
3. calculate a local SHA-256 over the downloaded bytes (the GitHub blob identifier is SHA-1 and is not a substitute);
4. record the parser version and raw row count;
5. store normalized derived-input digest and the exact paper symbol mapping;
6. keep the source CSVs outside the Luminous repository unless permission is obtained.

The current PR contains no third-party CSV. The two-candidate EV fixtures elsewhere in this PR are independently authored synthetic examples.

## 5. Reproduction phases

### P0 — source audit and row semantics

Deliver:
- pinned repository commit and complete directory inventory;
- sorted filenames and SHA-256 per file;
- exact row field counts and delimiters for every record type;
- units and source-to-paper-symbol crosswalk;
- explicit meaning of every trailing product flag/value;
- a manually reconciled light and heavy instance before enabling batch import;
- validation of the expected 150 + 150 instance inventory.

Reject unknown row shapes, duplicate IDs, malformed numeric tokens, mixed units, truncated records and undocumented flags. The parser must not silently skip columns or default missing fields.

### P1 — paper-faithful independent validator

Implement a small validator, independent of the optimizer, for:
- truck and cargo bounds;
- pallet and layer dimensions;
- available product quantity;
- volume and mass totals;
- non-overlap;
- total mass and the paper's front/rear axle reactions;
- the paper's longitudinal and transverse support semantics.

Use exact integer/rational arithmetic where possible. A paper-faithful result must identify which stability rule version it evaluated. Do not label it as a restraint or vehicle-safety certificate.

### P2 — matched optimizer tournament

Baseline set:
1. Published reference ILP/IM.
2. WIM.
3. SPTM variants (each of four pallet types).
4. BPTM.
5. HPM.
6. Deterministic first-fit-decreasing / extreme-point heuristic with a declared repair procedure.
7. GRASP / ALNS or other source-qualified matheuristics.
8. Exhaustive oracle on small synthetic instances only.
9. Learning-augmented branch-and-price only on the matching routing/loading problem, not as a false apples-to-apples comparison to the single-truck ILP.

Every candidate receives the same normalized input, objective, hard constraints and compute budget. Record solver/build, hardware, operating system, core/thread count, memory cap, time limit, seed, preprocessing time and all solver tolerances. Publish the best feasible incumbent and best bound at each time checkpoint.

### P3 — performance and service metrics

- feasible/invalid solution count;
- loaded product volume and volume utilization;
- loaded product mass and gross pallet mass;
- front/rear axle load and margin;
- pallet type mix and product homogeneity;
- exact bound and relative gap, plus optimality status;
- runtime to first feasible result and incumbent quality at 1, 10, 60, 300 and 3,600 seconds;
- memory and compute consumption;
- loading/unloading touches, number of pallet types, and operator-handling complexity;
- for multi-drop extensions: inaccessible items, LIFO or unloading-order failures, route-state cargo mass/CoM, rehandling time, blocked deliveries and axle/geometry changes after every stop.

Do not collapse these into a single weighted score. Report a Pareto frontier over load volume, solution quality, runtime and operational complexity. Hard feasibility failures are separate and non-compensatory.

## 6. Beyond the paper: EV and multi-drop extensions

Only after the paper-faithful static reproduction is independently checked:

1. Bind one shared customer item manifest across all candidate vehicles.
2. Allow candidate-specific cargo-bay geometry, door/aperture, obstruction, item placement and restraint records.
3. Replay route load/unload events and verify the exact onboard set after every stop.
4. Recalculate mass and x/y/z cargo CoM after every stop.
5. Hand off to separate per-axle, per-wheel, restraint, suspension and dynamic-vehicle models. Static pallet contact is not enough.
6. Join measured route energy, refrigeration/PTO/body auxiliary loads, charging and delivery outcomes through the existing #7240/#7410/#6707 owners.
7. Compare useful cargo service per energy and rand, not just loaded cubic metres.

This is where a trustworthy Luminous platform may extend beyond the reference paper: **one evidence-bound cargo state from product manifest to placement to route stop to physical measurement**, with independently checked optimization receipts. It is a research direction, not a result or novelty claim until compared and reviewed.

## 7. Proposed target ladder (not achieved)

- 100% exact row parse of all 300 files after schema semantics and rights are resolved.
- 100% agreement with manually reconciled reference subsets on source values and units.
- Zero false-feasible outputs on frozen hard negative controls.
- Independent validator and optimizer agree on feasibility for every reported candidate solution.
- Exact reproduction of selected paper tables within a preregistered tolerance using matched solver/hardware/configuration.
- At fixed 300-second budget, improve feasible solution volume/gap over declared baselines without weakening axle or support constraints.
- For multi-drop EV extensions, 100% manifest, route-state and axle handoff consistency; no candidate changes cargo quantity or route distance to appear superior.
- Retain rejected/timeout/unknown outputs, not just the winning solutions.

These are research qualification goals, not measured achievements.

## 8. Ownership and claim ceiling

- #6147 owns integrated 3D truck–drone loading/routing algorithms and optimizer competition.
- #8201 owns the paper/dataset source audit, paper-faithful reproduction and loading benchmark input interface.
- #8008 / #7950 owns road-EV geometry, manifest-state and candidate layout validation.
- #7987 owns longitudinal load allocation and axle handoff.
- #7985 owns robust uncertainty.
- #7986 owns fixed-mission matching.
- #7892 owns actual LC-02 CAD and geometry evidence.
- #7970/#7971 own admitted fleet data and mission schema.

No raw data redistribution, reproduction, SOTA improvement, real-vehicle safety, restraint adequacy, road legality or physical performance is claimed by this specification.


## 10. Local-only source audit utility

PR #7950 adds a Rust input-audit utility at:
- module: crates/apps/symtropy-ev-cargo-mission-bench/src/truck_loading_source_audit.rs
- CLI: crates/apps/symtropy-ev-cargo-mission-bench/src/bin/truck_loading_source_audit.rs

It accepts local light/ and heavy/ directory paths plus the pinned Git commit ID. v0.1 accepts only commit a90cae3e04b1d136d7e64bb0dc8b59c4923205c6 and explicitly labels the commit as caller-declared; the tool does not verify each local byte stream against the upstream Git blob. It performs no network access and does not upload, vendor or embed CSV data.

It checks:
- exact numeric instance filename inventory (0..149 expected in each class);
- missing, unexpected, duplicate-alias and unrecognized instance filenames;
- bounded file read size;
- section marker presence/order and declared record counts;
- numeric token syntax;
- per-section row-width histograms and intra-section width consistency;
- SHA-256 over the exact local bytes for every parsed file.

Run:

    cargo run -p symtropy-ev-cargo-mission-bench --bin truck_loading_source_audit -- /local/path/real_truck_loading_instances/light /local/path/real_truck_loading_instances/heavy a90cae3e04b1d136d7e64bb0dc8b59c4923205c6

The report deliberately labels semantic mapping as unmapped. The width histograms make the README mismatch machine-readable (sample truck rows 9 fields; pallet rows 6; product rows 12) without assigning meanings to undocumented fields. A clean structural audit is not proof that the field map or physical model is correct. A separate reviewed column-to-paper-symbol mapping and manually reconciled known-answer subset is still required before optimization input is enabled.

The utility's tests are synthetic parser-contract tests. It has not been run against the external 300-file data directory in this environment, and no successful dataset audit is claimed.

