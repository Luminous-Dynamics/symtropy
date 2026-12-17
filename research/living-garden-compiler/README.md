# Living Garden Core v0.1

A small, dependency-free Rust calculation core for the Living Garden Compiler research programme.

This crate is intentionally isolated from the Symtropy workspace. It is not a plant-growth simulator, irrigation controller, food-safety assessor, or medicinal recommendation engine.

## Included
- crop-interval net/gross irrigation calculation;
- roof rainfall capture estimate;
- tank storage balance with overflow and unmet demand;
- crop-cycle yield, irrigation and labour metrics;
- Land Equivalent Ratio helper for matched intercrop/sole-crop data;
- fail-closed edible-zone qualification gate;\n- deterministic plant/site feasibility evaluator with reason codes;\n- separate verification of the edible species, use and plant part.

## Important boundaries
- Inputs require explicit units in field names and caller documentation.
- Missing measurements remain Option values; they are not converted to zero.
- FAO-56 style ETc = Kc × ETo is a planning model under stated conditions, not an automatic irrigation instruction.
- Soil-water drawdown is an explicit input; do not give it a value unless measured or supported by a declared root-zone model.
- Food safety cannot be determined from this crate. The qualification gate only checks that required external reviews have recorded PASS.
- No hard-coded local Kc, crop calendar, contamination threshold, medicinal dose, or plant compatibility is provided.

## Run

~~~sh
cargo test --manifest-path research/living-garden-compiler/Cargo.toml
cargo fmt --manifest-path research/living-garden-compiler/Cargo.toml -- --check
~~~

The prototype currently has 9 authored tests in the calculation core and 10 in the feasibility module (19 total). Rust compilation was not available in the authoring environment when this prototype was prepared. These commands are required validation steps before any integration claim.
