# Analytical Fixture HU-DAY-001 — Rectangular Courtyard Sky-View Factor

**Status:** research prototype contract. The Rust source is standalone and is not yet a workspace crate. It includes a closed-form center-point sky-view factor and a single-sun-position wall-occlusion check.

## Question

Before expensive annual daylight simulation, can we reject or rank obviously poor courtyard proportions using a deterministic geometric indicator?

## Definition

For a centered point on the horizontal floor of a rectangular open-top courtyard with four equal-height vertical opaque walls, calculate the diffuse-sky view factor (SVF) under an isotropic sky assumption.

Let:
- W = courtyard width;
- L = courtyard length;
- H = wall height;
- a = W/2;
- b = L/2;
- qa = sqrt(a² + H²);
- qb = sqrt(b² + H²).

The closed-form result is:

SVF = (2/π) × [(a/qa) atan(b/qa) + (b/qb) atan(a/qb)]

All dimensions must use the same unit. The result is dimensionless and lies in [0, 1].

## Frozen golden fixtures

| Width | Length | Wall height | Expected center SVF |
|---:|---:|---:|---:|
| 10 | 10 | 0 | 1.000000000000000 |
| 10 | 10 | 5 | 0.554126423979572 |
| 10 | 10 | 10 | 0.239456470460774 |
| 10 | 20 | 5 | 0.669500039657535 |
| 10 | 20 | 10 | 0.360737482246160 |

## Companion direct-sun visibility check

The prototype also accepts one supplied solar altitude and azimuth and determines whether the sun's center clears the first courtyard wall from the center floor point. Azimuth is clockwise from north. This does not calculate solar position, sun-path duration, weather, direct normal irradiance, or annual sunlight exposure. Tests cover a square-court wall horizon and the directional difference between the 10 m and 20 m dimensions of a rectangular court.

## Required properties

- Zero wall height returns 1.
- Result is finite and in [0, 1].
- Increasing wall height at fixed plan dimensions reduces SVF.
- Swapping width and length preserves SVF.
- Uniformly scaling all dimensions preserves SVF.
- Invalid/non-finite inputs are rejected.
- Direct-sun visibility rejects below-horizon sun and solar altitudes outside [0°, 90°], and correctly distinguishes directional wall horizons.
- Closed-form output agrees with an independently implemented azimuth midpoint integral within 2e-9 for frozen test cases.

## Rust execution

The standalone prototype has no third-party dependencies:

```bash
rustc --edition=2024 --test prototypes/rectangular_court_svf.rs -o /tmp/court-svf-tests
/tmp/court-svf-tests
```

## Claim boundary

This is not daylight autonomy, annual sunlight exposure, daylight factor, glare, annual direct-sun duration, circadian exposure, or a plant-growth model. It samples only one point, assumes an idealized court and isotropic sky for SVF, and tests only a single externally supplied solar position for wall occlusion. It cannot qualify occupied space.

Use it only as a cheap early geometry screen. Final daylight analysis must use an IES LM-83-23-compatible annual method (or a documented equivalent), include sky/weather, glazing, reflectance, shading, surrounding obstructions, glare, and all regularly occupied spaces, and be cross-checked against a trusted daylight engine.

## Why this is useful

It creates a small, analytically testable bridge between district massing and expensive daylight simulation. It can expose the obvious trade-off between deeper walls and narrower courts without pretending to replace building-physics software.
