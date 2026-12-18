# Living Garden Core v0.1

A small, isolated Rust calculation and qualification core for the Living Garden Compiler research programme.

This crate is intentionally isolated from the Symtropy workspace. It is not a plant-growth simulator, irrigation controller, food-safety assessor, or medicinal recommendation engine.

## Included
- crop-interval net/gross irrigation calculation;
- roof rainfall capture estimate;
- tank storage balance with overflow and unmet demand;
- crop-cycle yield, irrigation and labour metrics;
- Land Equivalent Ratio helper for matched intercrop/sole-crop data;
- fail-closed edible-zone qualification gate;
- deterministic plant/site feasibility evaluator with reason codes;
- separate verification of the edible species, use and plant part;
- site-local oriented rectangle geometry with boundary and pairwise-clearance checks;
- concave/multipart polygonal site geometry with holes and explicit keep-out envelopes;
- adaptive-precision orientation predicates for polygon segment and winding tests;
- typed evidence receipts and fail-closed claim-support qualification;
- composite claim graphs that require explicit links from claims to supporting receipts.
- independent Shapely/GEOS fixture verification for both rectangular and polygonal geometry.

## Important boundaries
- Inputs require explicit units in field names and caller documentation.
- Missing measurements remain Option values; they are not converted to zero.
- FAO-56 style ETc = Kc × ETo is a planning model under stated conditions, not an automatic irrigation instruction.
- Soil-water drawdown is an explicit input; do not give it a value unless measured or supported by a declared root-zone model.
- Food safety cannot be determined from this crate. The qualification gate only checks that required external reviews have recorded PASS.
- No hard-coded local Kc, crop calendar, contamination threshold, medicinal dose, or plant compatibility is provided.
- Evidence receipt qualification does not itself hash source files, authenticate URIs, validate survey coverage or fuse sensor observations.

## Run

~~~sh
python -m pip install shapely==2.1.2
python tools/living-garden-compiler/generate_spatial_random_corpus.py --seed 20261218 --cases 256
python tools/living-garden-compiler/generate_polygon_random_corpus.py --seed 20261218 --cases 256
cargo fmt --manifest-path research/living-garden-compiler/Cargo.toml -- --check
cargo test --locked --manifest-path research/living-garden-compiler/Cargo.toml --all-targets
python tools/living-garden-compiler/verify_spatial_oracle.py
python tools/living-garden-compiler/verify_polygonal_oracle.py
~~~

The isolated crate now has 75 Rust unit tests, two rectangular fixture integration tests and two polygonal fixture integration tests. On tested commit `0f844b9709040bbac39d067fbeb379a5173f60fa`, CI passed formatting and compilation; all 75 unit and all four integration tests passed. The rectangular corpus matched GEOS in 277/277 cases (21 static + 256 seeded); the polygon corpus matched in 270/270 topology cases (14 static + 256 seeded), with 3 additional Rust application-contract rejection cases. CI pins Rust 1.96.0, Python 3.12, Shapely 2.1.2 and GEOS 3.13.1. Reports: [geometry](../../docs/research/living-garden-compiler/SPATIAL_GEOMETRY_VALIDATION_REPORT_V0_2.md) and [evidence receipts](../../docs/research/living-garden-compiler/EVIDENCE_RECEIPT_VALIDATION_REPORT_V0_1.md). A green standalone job qualifies only the declared geometry and evidence rule contracts, not the physical site or unsupported geometry.
