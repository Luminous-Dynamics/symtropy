# Symtropy Physical Asset Qualification v0.1

**Status:** initial computational contract; implementation scope is single connected closed shell with uniform density.  
**Date:** 2026-12-16

## 1. What is being qualified

This protocol defines how a triangle surface may support a mass-property result. It does not qualify a finite-element model, structural failure model, thermal field, acoustic model, or multi-material internal geometry.

A result is valid only for the represented solid, its coordinate frame, its unit scale, its density evidence, and the stated topology assumptions.

## 2. Input contract

- finite 3D physical-source vertex positions in metres, retained as f64 through integration;
- a runtime/render projection may store positions as f32, but its ordered vertices must match the f32 projection of the physical-source geometry exactly;
- triangle index buffer using unsigned 32-bit indices;
- index count divisible by three;
- each index within the vertex array;
- no triangle with repeated indices;
- no zero-area triangle within the declared tolerance;
- welded/index-connected topology; vertices duplicated only for UV seams or normal discontinuities must be resolved into a dedicated physical-solid representation before this integrator is called; no implicit welding is performed;
- one connected closed shell;
- every undirected edge used by exactly two faces, with opposing directed orientation;
- each vertex has one connected cyclic face-link (rejecting a pinched vertex with disconnected face fans);
- one finite, strictly positive uniform density in kg/m^3, matching the asset's declared density metadata exactly;

The initial Rust integrator rejects open surfaces, non-manifold edges, inconsistent orientation, non-manifold vertex links, disconnected shells, and spatially varying density. It does not yet detect geometric self-intersections or resolve nested void shells. It therefore emits a mathematical integration result with self_intersection_check = NOT_RUN; that result is provisional and must not be represented as physically qualified until a separate, independent self-intersection check has passed. Rejection is preferable to silently returning a physically plausible but unsupported value.

## 3. Tetrahedral integration

For each oriented triangle with vertices a, b, c, construct a signed tetrahedron from the origin.

    V_t = (a dot (b cross c)) / 6

Let s = a + b + c. The tetrahedron's first volume moment is:

    integral_T x dV = (V_t / 4) * s

Its second volume-moment matrix is:

    Q_t = (V_t / 20) * (s*s^T + a*a^T + b*b^T + c*c^T)

Sum the signed contributions over all triangles. A globally reversed but otherwise consistent winding may be normalized by flipping the sign of all accumulated integrals after topology validation. Mixed local orientation is rejected.

For uniform density rho:

    mass = rho * volume
    center_of_mass = integral(x dV) / volume

The inertia tensor about the origin is:

    I_origin = rho * (trace(Q) * identity - Q)

Shift to the center of mass using the parallel-axis theorem:

    I_com = I_origin - mass * ((c dot c) * identity - c*c^T)

All accumulation uses f64. Do not store only the three diagonal entries: preserve all six independent components of the symmetric tensor.

## 4. Numerical and topology requirements

- Apply an explicitly documented scale-aware degeneracy threshold.
- Use compensated summation or a stable accumulation strategy for large meshes when profiling demonstrates material error.
- Translate coordinates near a local reference origin before integration to reduce cancellation; transform the final center of mass back to the declared frame.
- Validate finite output, positive volume and mass, tensor symmetry, and positive semidefinite inertia within numerical tolerance. The current Rust implementation checks finiteness, constructs the tensor symmetrically, and checks its principal minors against scale-relative tolerances. Independent oracle tests and a separate self-intersection check remain required qualification evidence.
- Do not use a bounding box as an implicit substitute for mesh volume.
- Do not derive mass by summing vertex densities.
- Do not derive center of mass from vertex weights.
- Do not claim that per-meshlet mass properties are physical when a meshlet is an open fragment of a larger solid.

## 5. Analytical fixtures

At minimum:
- unit tetrahedron with volume = 1/6;
- axis-aligned box with analytical volume, center of mass and principal inertias;
- translated and rotated versions of both;
- reversed global winding;
- density scaling;
- malformed and open-shell negative controls, including non-manifold vertex fans.

For a solid box with dimensions a, b, c and mass m, principal central moments are:

    Ixx = m/12 * (b^2 + c^2)
    Iyy = m/12 * (a^2 + c^2)
    Izz = m/12 * (a^2 + b^2)

Independent reference calculations must not call the implementation under test.

## 6. Qualification output

A qualified result includes:
- geometry digest;
- topology validator version and report;
- units and coordinate frame;
- density value and evidence reference;
- volume, mass, center of mass and full inertia tensor;
- numerical tolerances and residuals;
- algorithm version;
- compiler/toolchain fingerprint;
- fixture/oracle version used for qualification.

Status values: PASS, FAIL, BLOCKED, NOT_APPLICABLE, INCONCLUSIVE. Missing density or invalid topology is BLOCKED or FAIL, never a default unit mass.

## 7. Deferred capabilities

Do not claim until independently implemented and tested:
- multi-material volumetric regions;
- shell thickness or hollow body reconstruction;
- internal cavities and nested shells;
- self-intersection repair;
- voxel or signed-distance reconstruction;
- FEM element quality or stress prediction;
- thermal/acoustic/electrical solver fidelity;
- uncertainty bounds for inferred geometry or density.

These require explicit material-region geometry, a documented reconstruction method, uncertainty propagation, and independent validation.
