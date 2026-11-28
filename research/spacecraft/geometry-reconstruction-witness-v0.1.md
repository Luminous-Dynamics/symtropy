# Independent Spacecraft Geometry-to-Jacobian Witness v0.1

Status: executable research instrument; no physical or flight qualification.

Parent work: [#7966](https://github.com/Luminous-Dynamics/symtropy/issues/7966), [PR #7967](https://github.com/Luminous-Dynamics/symtropy/pull/7967).

## Why a second implementation

The observability scorer must not trust a candidate-supplied Jacobian. This producer independently reconstructs a local measurement Jacobian from a declared target geometry, camera calibration, world-to-camera pose and correspondence set. The scorer remains a separate implementation. The pair creates a producer/evaluator seam: a correct eigensolver cannot hide a wrong projection model, and a plausible residual cannot substitute for a correct geometry binding.

## v0.1 model

The executable covers a pinhole camera with explicitly declared zero lens distortion. It transforms each target-frame landmark into camera coordinates and projects it using the supplied intrinsics. The local perturbation is a left-multiplicative camera-frame SE(3) perturbation with columns [vx, vy, vz, wx, wy, wz].

For camera-frame point p = (x,y,z), projection h(p), and tangent perturbation dxi, the derivative is reconstructed as:

J = dh/dp [ I | -[p]x ]

with the two image-coordinate rows emitted per correspondence. Per-coordinate information weights are duplicated for the two pixel residuals. The output also contains predicted pixels, residuals, all revision identities, and SHA-256 over the exact input bytes.

## Fail-closed input contract

- All identity/revision strings must be non-empty.
- Camera dimensions and focal lengths must be positive; principal point must lie inside the image.
- Only distortion_model = none is accepted in v0.1. Distorted or fisheye optics require an explicit later model, not silently ignored coefficients.
- The world-to-camera rotation must be finite, orthonormal within 1e-6, and have determinant +1 within 1e-6.
- Landmark IDs must be unique, pixel observations must lie inside image bounds, weights must be finite and positive, and transformed points must be in front of the camera.
- Unknown JSON fields are rejected. The implementation does not guess transform direction or coordinate convention.

## Known limitations and next extensions

This is an independent implementation of a declared pinhole measurement model, not proof that supplied intrinsics, geometry, pose or correspondences match a physical scene. The input SHA-256 is an integrity binding to the bytes consumed, not source authentication. The information_weight values are assumptions supplied by the experiment, not calibrated noise claims.

The evaluator must separately compare correspondence IDs and source/revision identities against hidden truth, and then run the scorer over emitted rows. A wrong but internally consistent geometry can still yield a well-conditioned Jacobian. Global symmetry/identifiability, shared calibration faults, robust perturbation envelopes and empirical held-out challenges remain separate.

Planned v0.2:
1. Brown–Conrady distortion with typed calibration and independently checked coefficient ranges.
2. Explicit target-to-camera versus camera-to-target transform negative controls.
3. SE(3) finite-difference and frame-change metamorphic suites, including covariance/scale transport.
4. Multi-camera and bearing-only measurement models as separate typed models; never mix measurement units without explicit covariance/weight semantics.
5. Geometry-source manifest and evaluator-only correspondence oracle for hidden label verification.

No pose authority, sensor actuation, maneuver authority, HIL or flight-readiness claim is added.
