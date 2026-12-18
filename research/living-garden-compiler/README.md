# Living Garden Core v0.1

A small, isolated Rust calculation and qualification core for the Living Garden Compiler research programme.

This crate is intentionally isolated from the Symtropy workspace. It is not a plant-growth simulator, irrigation controller, food-safety assessor, or medicinal recommendation engine.

## Included
- crop-interval net/gross irrigation calculation;
- roof rainfall capture estimate;
- tank storage balance with overflow and unmet demand;
- crop-cycle yield, irrigation and labour metrics;
- Land Equivalent Ratio helper for matched intercrop/sole-crop data;
- fail-closed edible-zone qualification and plant/site feasibility gates;
- site-local rectangular and polygonal geometry, including holes, multipart sites and keep-outs;
- adaptive-precision orientation predicates for polygon topology;
- typed evidence receipts and fail-closed support qualification;
- composite claim graphs with explicit requirement-to-receipt links;
- derivation lineage for derived measurements and model estimates, including method/software/parameter identity, accountable agent, typed parent policies, cycle detection and integrity propagation;
- hard-gated interval-aware Pareto selection that excludes failed/unknown candidates and preserves non-dominated trade-offs without weighted score collapse;
- independent Shapely/GEOS fixture verification for rectangular and polygonal geometry.

## Important boundaries
- Inputs require explicit units in field names and caller documentation.
- Missing measurements remain Option values; they are not converted to zero.
- FAO-56 style ETc = Kc × ETo is a planning model under stated conditions, not an automatic irrigation instruction.
- Soil-water drawdown is an explicit input; do not supply it unless measured or supported by a declared root-zone model.
- Food safety cannot be determined from this crate. The qualification gate only checks that required external reviews have recorded PASS.
- No hard-coded local crop coefficients, crop calendars, contamination thresholds, medicinal doses or plant compatibility are provided.
- Evidence receipt qualification does not itself hash source files, authenticate URIs, validate survey coverage or fuse sensor observations.
- Derivation lineage validates the declared evidence dependency graph and integrity states supplied by ingestion. It does not independently recompute method/parameter hashes or establish scientific validity.
- Polygon feature envelopes must already include any required clearance expansion. Polygon buffering and exact Euclidean clearance are not implemented.

## Run

~~~sh
python -m pip install shapely==2.1.2
python tools/living-garden-compiler/generate_spatial_random_corpus.py --seed 20261218 --cases 256
python tools/living-garden-compiler/generate_polygon_random_corpus.py --seed 20261218 --cases 256
python tools/living-garden-compiler/generate_pareto_random_corpus.py --seed 20261218 --cases 512
cargo fmt --manifest-path research/living-garden-compiler/Cargo.toml -- --check
cargo test --locked --manifest-path research/living-garden-compiler/Cargo.toml --all-targets
python tools/living-garden-compiler/verify_spatial_oracle.py
python tools/living-garden-compiler/verify_polygonal_oracle.py
~~~

At the previously validated code commit 605d4d62beae9bea82385fbbb7b24ddf73c87552, the crate passed 83 unit tests and four fixture integration tests. Rectangular geometry matched GEOS in 277/277 cases; polygonal topology matched in 270/270 cases, with three additional Rust input-contract rejection cases. The new evidence-lineage module adds 14 unit tests and the Pareto selector adds 14 unit tests, for an expected total of 111 Rust unit tests plus five integration tests. The new lineage/Pareto code has not yet been included in a successful CI result; do not treat it as validated until the workflow passes on the exact code commit.

CI pins Rust 1.96.0, Python 3.12, Shapely 2.1.2 and GEOS 3.13.1. See [the current standalone validation report](../../docs/research/living-garden-compiler/STANDALONE_VALIDATION_REPORT_V0_3.md), [evidence lineage contract](../../docs/research/living-garden-compiler/EVIDENCE_DERIVATION_LINEAGE_V0_1.md) and [lineage benchmarks](../../docs/research/living-garden-compiler/LINEAGE_BENCHMARKS_V0_1.md).

See also [Pareto contract](../../docs/research/living-garden-compiler/PARETO_OPTIMIZATION_CONTRACT_V0_1.md), [Pareto benchmarks](../../docs/research/living-garden-compiler/PARETO_BENCHMARKS_V0_1.md), [field sampling design](../../docs/research/living-garden-compiler/FIELD_SAMPLING_DESIGN_V0_1.md), and [field-trial benchmarks](../../docs/research/living-garden-compiler/FIELD_TRIAL_BENCHMARKS_V0_1.md).
