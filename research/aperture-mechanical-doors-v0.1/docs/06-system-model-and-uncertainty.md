# Generalized 3D Payload and Uncertainty Model

## Why extend the model?

Furniture-integrated doors may carry payload outside the nominal leaf thickness and beyond its rectangular face. A leaf-bounded payload model is therefore insufficient for general bookcase geometry.

## Coordinates and equations

Use a right-handed datum: x across the leaf from its left edge, y through depth from the front datum, z vertically from the bottom datum. The pivot axis is vertical through (xp, yp).

For point masses mi at (xi, yi, zi):
- M = sum(mi)
- xCG = sum(mi*xi)/M, likewise yCG and zCG
- Jz = sum(mi*((xi-xp)^2 + (yi-yp)^2))

For a uniform rectangular leaf add centroidal inertia m(w^2+t^2)/12 and the parallel-axis offset.

Gravity moment about a support datum is rCG cross (0,0,-Mg). Horizontal eccentricity creates overturning moments. Height does not create yaw torque about an ideal vertical pivot. Actual support reactions require a 3D free-body diagram and actual bearing/anchor geometry.

## Boundaries

Point masses approximate books/equipment; they do not model distributed stiffness/contact. Leaf mass is uniform unless measured or discretized. The model omits bearing friction, clearance, wear, backlash, support compliance, pressure fields, stresses, fastener loads and fatigue. It is not a structural or safety design tool.

## Uncertainty protocol

Identify uncertainty for mass, coordinates, pivot location, force/torque sensor, angle sensor and handle radius. Separate repeatability, resolution, calibration and geometry uncertainty. Propagate using a justified first-order or Monte Carlo method. Do not assign distributions without evidence. Report standard/expanded uncertainty, coverage factor, assumptions and sensitivity.

## Negative controls

Reject non-finite/non-positive masses, missing coordinates, invalid pivots, zero/negative handle radius and mismatched units. The generalized payload model intentionally permits coordinates outside the nominal leaf footprint; structural feasibility remains outside scope.
