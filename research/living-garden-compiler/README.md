# Living Garden Core v0.1

A small, dependency-free Rust calculation core for the Living Garden Compiler research programme.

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
- static and seeded randomized geometry fixture verification against GEOS.

## Important boundaries
- Inputs require explicit units in field names and caller documentation.
- Missing measurements remain Option values; they are not converted to zero.
- FAO-56 style ETc = Kc × ETo is a planning model under stated conditions, not an automatic irrigation instruction.
- Soil-water drawdown is an explicit input; do not give it a value unless measured or supported by a declared root-zone model.
- Food safety cannot be determined from this crate. The qualification gate only checks that required external reviews have recorded PASS.
- No hard-coded local Kc, crop calendar, contamination threshold, medicinal dose, or plant compatibility is provided.

## Run

~~~sh
python -m pip install shapely==2.1.2
python tools/living-garden-compiler/generate_spatial_random_corpus.py --seed 20261218 --cases 256
cargo fmt --manifest-path research/living-garden-compiler/Cargo.toml -- --check
cargo test --locked --manifest-path research/living-garden-compiler/Cargo.toml --all-targets
python tools/living-garden-compiler/verify_spatial_oracle.py
~~~

The crate has 37 unit tests (9 calculation, 10 feasibility, 18 spatial geometry) and two fixture integration tests. The hand-authored corpus contains 21 cases. The second corpus is generated deterministically from seed 20261218 and contains 256 layouts labelled by Shapely/GEOS; the generator must run before Rust compilation because the test embeds the generated JSON with include_str!. CI pins Rust 1.96.0, Python 3.12 and Shapely 2.1.2. A green standalone job proves only the declared rectangular geometry and fixture contract, not the physical site or any unsupported geometry.
