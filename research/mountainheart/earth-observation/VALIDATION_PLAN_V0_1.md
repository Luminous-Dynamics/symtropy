# Validation plan — Mountainheart Earth-observation evidence v0.1

## Purpose

Validate the evidence contract and the interfaces around it before any satellite product is ingested. This plan does not assert that the schema has been executed by a validator or that any real observation is available.

## A. Manifest structural tests

Positive cases:
- A synthetic optical asset manifest with UTC acquisition/processing timestamps, a declared projected CRS, declared vertical reference, valid SHA-256 shape, pixel spacing, quality masks and processing lineage.
- A synthetic SAR asset manifest with orbit direction, polarisation, incidence angle, coherence mask and processing lineage.
- A synthetic elevation asset manifest with explicit height type, geoid model where applicable, vertical accuracy and confidence interpretation.

Negative controls (must reject or remain quantitatively unusable):
1. Missing source checksum.
2. Invalid checksum length or non-hex character.
3. Missing acquisition timestamp or timestamp without timezone.
4. Unknown horizontal CRS.
5. Unknown vertical reference or height type marked unknown.
6. Elevation units omitted or not convertible to metres.
7. Zero, negative or non-finite pixel spacing.
8. Missing nodata declaration.
9. Optical input with no cloud/shadow quality-mask assessment.
10. SAR displacement input with no coherence/layover/shadow quality assessment.
11. quantitative_use_allowed=true with non-empty rejection reasons.
12. A derived asset with no processing lineage or run identifier.
13. A displacement product with no reference epoch / reference-point metadata in its processing parameters.
14. An asset whose source product or processing baseline has been superseded without an explicit version pin.

Validator configuration must assert JSON Schema format constraints (for example, date-time and URI); JSON Schema implementations may treat formats as annotations unless format assertion is enabled.

## B. Terrain-model synthetic tests

- Quadratic bowl: compare both cell diagonals against a high-resolution analytic/reference integral.
- Saddle: expose diagonal sensitivity and sign changes.
- Asymmetric ridge: test steep gradient and non-symmetric triangulation response.
- Flat plane: exact zero intervention under either diagonal.
- Constant vertical datum shift applied to both terrain and design: invariant cut/fill.
- Terrain-only vertical shift: expected changed result; catches accidental datum conflation.
- NoData hole: no interpolation or zero-fill; area is explicitly unknown.
- Boundary mask: compare cell-centre, all-touched and fractional-coverage semantics.
- Fractional mask area: area accounting reconciles with polygon intersection.
- Bounded elevation error: upper/lower cut/fill envelopes are conservative for every tested vertex perturbation.
- Correlated vertical bias: test common-mode offset separately from independent per-cell noise.

## C. Terraced grading tests

- One patch reproduces the planar reference model.
- Two adjacent coplanar patches reproduce a single patch.
- Adjacent patches with a declared step have a bounded discontinuity and no double-counted boundary.
- Overlapping patches reject unless an explicit priority/union policy is supplied.
- Gaps reject or are reported as unmodelled; they are not silently treated as zero-depth terrain.
- Retaining-wall / vertical-face quantities are excluded from surface cut/fill and reported as a separate unmodelled engineering component.

## D. Independent comparison

For every shared fixture, pin:
- input raster/grid checksum;
- horizontal CRS and vertical reference;
- cell-centre / pixel-area interpretation;
- nodata and mask rules;
- interpolation / triangulation semantics;
- software version and command/settings;
- output checksum and numerical difference.

The oracle comparison is invalid if those semantics differ. A match establishes cross-implementation consistency for the fixture, not real-world accuracy.

## E. Field validation before design use

- Survey control and benchmark closure documented.
- Checkpoints withheld from model fitting and reported separately.
- Vertical and horizontal residuals reported with distribution, bias, RMSE, quantiles and spatial pattern.
- Terrain class and slope class stratification included.
- Vegetation/building surface artefacts identified.
- Independent surveyor review and geotechnical interpretation required for design gates.

## Exit criteria

The protocol may advance from proposal to an executable benchmark only when:
1. Schema validation is run with format assertion and positive/negative fixtures.
2. Synthetic terrain tests are implemented and executed.
3. Both diagonal models and mask semantics are explicit.
4. Uncertainty model and correlated-error treatment are documented.
5. Independent oracle semantics are matched.
6. The exact commit SHA and machine-readable test receipts are retained.

No exit criterion is satisfied by documentation alone.
