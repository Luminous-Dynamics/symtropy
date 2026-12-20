# Reference and Claim Boundary

## 1. Model source

The reference is the linearized Carvallo-Whipple bicycle model from:

J. P. Meijaard, J. M. Papadopoulos, A. Ruina and A. L. Schwab (2007), "Linearized dynamics equations for the balance and steer of a bicycle: a benchmark and review", Proceedings of the Royal Society A, 463(2084), 1955–1982. DOI: 10.1098/rspa.2007.1857.

The BicycleParameters project provides a public implementation/reference, with a standard benchmark example and data schema:
- https://bicycleparameters.readthedocs.io/stable/gallery/examples/plot_benchmark.html
- https://bicycleparameters.readthedocs.io/stable/data.html
- https://bicycleparameters.readthedocs.io/stable/api/bicycle.html
- https://arendschwab.com/research/benchmarkbicycle/

## 2. Equation and ordering

The canonical model is:

    M q_ddot + v C1 q_dot + (g K0 + v^2 K2) q = F

with q = [roll, steer]. The state-space implementation in this crate uses:

    x = [roll, steer, roll_rate, steer_rate]
    u = [roll_torque, steer_torque]

The coefficient matrices are real 2x2 matrices. M must be invertible. Forward speed v is constrained to be non-negative and g must be positive.

## 3. Published matrices

BicycleParameters' standard benchmark example publishes the following entries to three decimal places:

M =
    [[80.817, 2.319],
     [2.319, 0.298]]

C1 =
    [[0.000, 33.866],
     [-0.850, 1.685]]

K0 =
    [[-80.950, -2.600],
     [-2.600, -0.803]]

K2 =
    [[0.000, 76.597],
     [0.000, 2.654]]

g = 9.81 m/s^2.

The displayed parameter set is at 4.6 m/s, but the four canonical coefficient matrices are independent of the chosen evaluation speed; speed enters separately in the model equation.

## 4. Published eigenvalue examples

The public benchmark example gives:
- 0 m/s: -5.531, -3.132, +5.531, +3.132.
- 2 m/s: +2.682 ± 1.681i, -3.072, -8.674.
- 5 m/s: -0.323, -0.775 ± 4.465i, -14.078.
- 8 m/s: +0.143, -2.693 ± 8.460i, -20.279.

The values are rounded to three decimals. The independent Python verifier reconstructs characteristic quartic coefficients from the displayed canonical matrices, solves the quartic with Durand-Kerner iteration, and compares unordered root sets. The absolute root tolerance is 0.03 s^-1 to accommodate the truncation/rounding of public coefficient matrices. This is a code/reference check, not a precision validation of the original paper.

## 5. What the model says—and does not say

The canonical linearized Whipple model concerns the balance and steer coordinates of a bicycle near an upright, constant-forward-speed configuration. Its self-stability/eigenmodes are not the same as rider controllability, obstacle negotiation, low-speed handling, braking stability or safety.

The physical parameter conversion covers the idealized benchmark's rear wheel, rear frame, front assembly and front wheel only. It does not implement:
- added cargo bodies, cargo boxes, racks, trailers or passenger rigid bodies;
- measured rider inertial properties or active rider control;
- nonlinear contact, tire force, tire relaxation or wheel lift;
- frame/fork flexibility or structural failure;
- braking or brake thermal dynamics;
- obstacle impacts or suspension;
- a product safety or conformity case.

A rider-controller or cargo-cycle claim requires additional model layers and measured calibration/validation data.

## 6. Extension plan

1. Reproduce this benchmark at the original canonical-matrix and eigenvalue levels.
2. Extend the verified 24-parameter mapping with cargo, battery, passenger and trailer rigid bodies using explicit coordinate transforms and inertia tensors.
3. Differentially compare the extended model with Symtropy multibody simulation and an independent multibody reference.
4. Add measured rider mass/inertia and rider-control identification; separate calibration and held-out validation riders.
5. Reproduce published cargo-loading/rideability trends before designing a cargo-specific platform.
6. Reproduce published cargo-loading/rideability trends before designing a new cargo-specific platform.


## 7. Physical parameter conversion

The 24-field `WhippleBenchmarkParameters24` structure maps the standard rear wheel, rear frame, front assembly and front wheel rigid bodies into the canonical matrices. The mapping is independently implemented in Rust and a standard-library Python verifier.

The standard benchmark physical inputs are rounded to three decimals. Reconstructing the canonical matrices from those displayed values yields maximum absolute entry errors versus the rounded public matrix table of approximately:
- M: 0.0005
- C1: 0.0018
- K0: 0.0010
- K2: 0.0044

The accepted 0.005 tolerance is explicit and is driven by parameter rounding. We do not replace those results with the canonical matrix table or claim hidden precision.

This is still the idealized benchmark bicycle. It does not yet derive additional cargo or rider rigid bodies. Cargo, battery, passenger and trailer additions require explicit local frames, coordinates, mass and full inertia tensors, parallel-axis transformations, then independent comparison against a multibody reference.


## 7. Physical parameter conversion and source precision

The 24-field `WhippleBenchmarkParameters24` structure maps the standard rear wheel, rear frame, front assembly and front wheel into M, C1, K0 and K2. It is implemented independently in Rust and cross-checked with a standard-library Python implementation.

Reference sources:
- Meijaard et al. 2007: DOI 10.1098/rspa.2007.1857.
- BicycleParameters source implementation: https://github.com/moorepants/BicycleParameters/blob/master/bicycleparameters/bicycle.py
- Public benchmark example: https://bicycleparameters.readthedocs.io/stable/gallery/examples/plot_benchmark.html

The source physical parameters and published canonical matrices are both rounded to three decimals. Reconstructing matrices from the displayed physical parameters produces maximum absolute entry differences of approximately 0.0005 (M), 0.0018 (C1), 0.0010 (K0) and 0.0044 (K2). The verifier therefore uses a declared 0.005 tolerance. These small differences are retained; no rounded matrix value is forced into the physical-parameter result.
