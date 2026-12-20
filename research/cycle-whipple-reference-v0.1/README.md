# Cycle Whipple Reference v0.1

A dependency-free Rust reference for converting canonical Carvallo-Whipple coefficient matrices into a four-state/two-input linear state-space model and its characteristic quartic.

**Status:** canonical linear bicycle benchmark only. Not a cargo-cycle model, human-control model or physical validation.

## Model and convention

    M q_ddot + v C1 q_dot + (g K0 + v^2 K2) q = F

    q = [roll_angle, steer_angle]
    x = [roll_angle, steer_angle, roll_rate, steer_rate]
    u = [roll_torque, steer_torque]

    A = [ 0             I
         -M^-1 K(v)   -M^-1 v C1 ]

    B = [ 0
          M^-1 ]

where K(v) = g K0 + v^2 K2.

The crate also expands:

    det(M lambda^2 + v C1 lambda + g K0 + v^2 K2)

into a quartic with ascending coefficients.

## Source benchmark

Meijaard, Papadopoulos, Ruina and Schwab (2007), DOI 10.1098/rspa.2007.1857. Public canonical matrices and eigenvalue examples are reproduced in the BicycleParameters 1.5.2 documentation. The published coefficient matrices are rounded to three decimal places, which limits root agreement with the more precise literature data.

See docs/reference-and-claim-boundary.md.

## Run

~~~sh
cargo test --manifest-path research/cycle-whipple-reference-v0.1/Cargo.toml --locked
cargo clippy --manifest-path research/cycle-whipple-reference-v0.1/Cargo.toml --all-targets --locked -- -D warnings
python3 research/cycle-whipple-reference-v0.1/tools/verify_meijaard2007.py
python3 research/cycle-whipple-reference-v0.1/tools/verify_physical_parameters.py
~~~

## Included

- Published 2x2 canonical matrices and a 24-field physical-parameter-to-canonical conversion.
- Matrix inverse validation and 4x4 A / 4x2 B construction.
- Characteristic polynomial coefficients.
- Frozen published eigenvalue fixture at 0, 2, 5 and 8 m/s.
- Independent standard-library Python root solver (Durand-Kerner) and unordered root-set check.
- Independent standard-library Python implementation of the physical-parameter mapping.
- Unit tests for state ordering, matrix equivalence, physical-parameter reconstruction, inertia validity, quartic leading coefficient, singular M and invalid speed/data.

## Non-claims

The physical parameter conversion reproduces the idealized standard benchmark only. No cargo mass or inertia has been added. No nonlinear tire/contact dynamics, rider control, frame flexibility, obstacle model, braking, passenger protection, safety claim, certification or roadworthiness claim is made.

The standard benchmark is a necessary verification anchor, not evidence that the model predicts a cargo cycle.


## Physical parameters to canonical matrices

`WhippleBenchmarkParameters24::to_canonical_matrices()` derives M, C1, K0 and K2 from the 24 parameters used by the standard Meijaard benchmark: wheelbase, trail, steer-axis tilt, wheel radii, component masses, centre-of-mass coordinates and component inertias.

The standard input values and public canonical matrices are each rounded to three decimal places. The Python verifier independently reproduces the mapping and applies an explicit 0.005 matrix-entry tolerance; it does not present rounded inputs as full-precision truth. The source values produce a slightly different K2 term than the rounded canonical table, which is retained rather than hidden.



The physical parameter path is separately verified by `tools/verify_physical_parameters.py`. It compares M, C1, K0 and K2 derived from the 24-field standard parameter set to the public three-decimal canonical matrix table using a declared 0.005 tolerance.


## Fixed rear-frame cargo and battery body extension

The separate follow-on workstream `CYCLE-WHIPPLE-LOAD-COMPOSITION-001` (#8293) composes rigid bodies that are fixed to the rear/main frame. It is limited to batteries, rear decks, rear cargo boxes and accessories that are symmetric about the bicycle centre plane. It uses explicit COM and Ixx/Ixz/Izz inertia and the Meijaard/BicycleParameters xz product-of-inertia convention.

It does not model a Long John front box coupled through a separate steering linkage. That requires its own steering transmission and multibody kinematic model; see CYCLE-LONG-JOHN-STEERING-001 (#8296).
