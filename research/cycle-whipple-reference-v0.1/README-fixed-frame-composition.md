# Whipple Fixed Rear-Frame Load Composition v0.1

A bounded extension to the canonical Whipple physical-parameter model that composes additional rigid bodies fixed to the rear/main frame.

**Status:** analytic rigid-body composition only. It does not model front-loader steering linkage kinematics, rider control, nonlinear contact, tire dynamics, handling or safety.

## Supported bodies

- Battery pack.
- Rear cargo deck.
- Fixed rear cargo box.
- Fixed accessory module.

Each body requires a unique stable ID, mass, COM coordinate (x,z) and COM inertia (Ixx,Ixz,Izz) expressed in the benchmark's coordinate axes.

Bodies must be rigidly fixed to the rear/main frame and symmetric about the bicycle centre plane. This module is unsuitable for Long John front-loader boxes coupled to a separate steering linkage, trailers, leaning trikes or bodies with lateral offset.

## Composition

The function compose_fixed_rear_frame_bodies combines the base rear frame and a stable ID-sorted body list. It uses the parallel-axis theorem and updates only the rear-frame mass, COM x/z and Ixx/Ixz/Izz.

The xz product-of-inertia convention follows the Meijaard/BicycleParameters implementation:

    Ixz_composite = Σ (Ixz_i - m_i * dx_i * dz_i)

Duplicate or blank IDs, non-finite values, non-positive mass and invalid inertia tensors are rejected. Input permutation should produce bit-identical outputs on the same target/toolchain.

## Known-answer vector

Base standard benchmark rear frame:
- 85 kg;
- COM x = 0.300 m, z = -0.900 m;
- Ixx = 9.200 kg m², Ixz = 2.400 kg m², Izz = 2.800 kg m².

Additional battery:
- 15 kg;
- COM x = 0.750 m, z = -0.450 m;
- Ixx = 0.200 kg m², Ixz = 0.015 kg m², Izz = 0.600 kg m².

Expected composite:
- mass = 100 kg;
- COM x = 0.3675 m, z = -0.8325 m;
- Ixx = 11.981875 kg m²;
- Ixz = -0.166875 kg m²;
- Izz = 5.981875 kg m².

These are synthetic arithmetic values, not measured battery or frame data.

## Run

~~~sh
cargo fmt --manifest-path research/cycle-whipple-reference-v0.1/Cargo.toml -- --check
cargo test --manifest-path research/cycle-whipple-reference-v0.1/Cargo.toml --locked
cargo clippy --manifest-path research/cycle-whipple-reference-v0.1/Cargo.toml --all-targets --locked -- -D warnings
python3 research/cycle-whipple-reference-v0.1/tools/verify_fixed_body_composition.py
~~~

## Claim ceiling

This composes fixed planar rigid bodies into the rear-frame mass/inertia of the canonical linearized bicycle model. It is not an all-cargo-cycle model, Long John model, rider model, nonlinear dynamics model or physical safety validation.
