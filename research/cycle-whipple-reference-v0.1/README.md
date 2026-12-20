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
~~~

## Included

- Published 2x2 canonical matrices.
- Matrix inverse validation and 4x4 A / 4x2 B construction.
- Characteristic polynomial coefficients.
- Frozen published eigenvalue fixture at 0, 2, 5 and 8 m/s.
- Independent standard-library Python root solver (Durand-Kerner) and unordered root-set check.
- Unit tests for state ordering, matrix equivalence, quartic leading coefficient, singular M and invalid speed/data.

## Non-claims

No direct physical parameter-to-canonical-matrix conversion is implemented yet. No cargo mass or inertia has been added. No nonlinear tire/contact dynamics, rider control, frame flexibility, obstacle model, braking, passenger protection, safety claim, certification or roadworthiness claim is made.

The standard benchmark is a necessary verification anchor, not evidence that the model predicts a cargo cycle.
