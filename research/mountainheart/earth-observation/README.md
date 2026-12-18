# Mountainheart Earth-observation evidence and terrain-data protocol v0.1

**Status:** research proposal; no real parcel imagery or elevation data ingested; no site condition inferred.

## 1. Terminology and scope

Use **Earth observation (EO)** for satellite measurements of Earth's surface and atmosphere. Reserve *satellite telemetry* for spacecraft/platform engineering data (health, tracking, command and instrument status).

This protocol defines how EO products may inform Mountainheart's terrain benchmark. It does not make satellite products construction surveys, geotechnical investigations, hydrological determinations, ecological assessments, or regulatory approvals.

## 2. Sensor roles

| Source / product | Intended role | Do not use it to claim |
|---|---|---|
| Copernicus DEM GLO-30 | Regional terrain context, broad slope/catchment screening, initial AOI reconnaissance | Pad-level grading, parcel boundary, bare-earth elevations, foundation design, slope safety |
| Sentinel-1 SAR | Surface-change screening; carefully qualified time-series / InSAR deformation screening; wetness/flood context | Groundwater level, subsurface movement, or millimetre-scale stability without a validated processing chain and field controls |
| Sentinel-2 multispectral | Land cover, vegetation condition, burn scars, seasonal change, surface-water context | Species-level ecology, legal habitat status, or fine boundary mapping |
| Landsat Collection 2 | Long-term land-cover, vegetation, surface-water and thermal trend context | Site-scale geometry; products are 30 m surface-reflectance grids |
| GEDI / ICESat-2 | Sampled canopy structure and height context | A continuous, parcel-wide canopy surface |
| SANSA archive / commercial high-resolution EO | Historical imagery and higher-resolution reconnaissance where access/licensing permits | Accuracy or availability not established by the product metadata |
| Aerial / UAV photogrammetry or LiDAR | Detailed surface mapping when appropriately controlled and validated | Bedrock, groundwater, or subsurface conditions |
| Survey control + geotechnical fieldwork | Local ground truth and engineering design inputs | Anything outside the survey/investigation scope |

Copernicus DEM GLO-30 reports <4 m absolute vertical accuracy at 90% linear error and <2 m relative vertical accuracy on slopes <=20%, <4 m on steeper slopes (90% point-to-point error). It is therefore a regional screening surface, not a grading survey. Confirm the product edition, tile metadata and vertical reference for every acquired asset.

Sentinel-1 SAR is valuable because radar acquisitions are not dependent on daylight and are less constrained by cloud than optical imagery. InSAR results are conditional on coherence, geometry, atmospheric correction, orbit/baseline, land cover and processing choices. Vegetated mountain terrain can decorrelate. Treat a missing or low-coherence result as **unknown**, never as zero movement.

Sentinel-2 and Landsat are complementary: Sentinel-2 has four 10 m bands, six 20 m bands and three 60 m bands, with a nominal five-day combined-constellation revisit at the equator; Landsat supplies a much longer historical record at 30 m surface-reflectance resolution. These are sensor/product sampling specifications, not guaranteed cloud-free observation frequency. GEDI and ICESat-2 add sampled vertical vegetation structure, not dense parcel coverage.

## 3. Evidence hierarchy

1. **Regional EO screening:** identify broad terrain, land-cover, water and change patterns.
2. **High-resolution surface model:** acquire aerial/UAV/LiDAR or suitable local survey data for detailed geometry.
3. **Survey control:** tie horizontal and vertical references to documented control and benchmarks.
4. **Subsurface investigations:** geotechnical boreholes, test pits, in-situ tests, groundwater monitoring and specialist assessments.
5. **Independent verification:** compare derived geometry and engineering conclusions against independent methods and qualified reviewers.

A satellite-derived observation may trigger an investigation. It cannot close a geotechnical, ecological, water-law or building-safety gate.

## 4. Required provenance for every raster or observation

Every input must retain:

- immutable source identifier, provider, collection/product name and product version;
- acquisition time (UTC), processing time, processing baseline and processing software/version;
- original asset checksum and retrieval URI/catalogue identifier;
- sensor, band/polarisation, orbit direction and incidence-angle metadata where applicable;
- native pixel spacing, effective spatial resolution, coverage and nodata semantics;
- horizontal CRS (authority/code and WKT), coordinate epoch where relevant;
- vertical CRS/datum, geoid model and height type (ellipsoidal, orthometric, tidal, or unknown);
- stated accuracy, confidence level, validation method and known limitations;
- cloud/shadow/snow masks for optical products; layover/shadow/coherence masks for SAR;
- all resampling, reprojection, filtering, mosaicking, interpolation and clipping operations;
- AOI geometry/version and mask semantics;
- operator or automated pipeline identity and reproducible run identifier.

Unknown datum, unknown units, missing acquisition time, invalid georeferencing, or missing checksum blocks use in quantitative terrain calculations.

## 5. Coordinate and vertical-datum policy

Never combine elevations until horizontal CRS and vertical reference are explicitly reconciled. Record the source and target CRS, transformation operation, grid files and versions. Do not silently treat ellipsoidal heights as orthometric heights or assume two products share a geoid.

The terrain benchmark currently assumes a local Cartesian grid in metres. A future ingestion adapter must transform data into that local frame through an explicit, recorded operation. Keep the original source raster immutable.

## 6. Terrain benchmark extensions

### 6.1 Triangulation sensitivity

Implement both cell diagonals as separate, explicit mesh definitions. Use curved synthetic surfaces with known analytic functions (quadratic bowls, saddles, ridges and asymmetric hills). Report cut/fill for each diagonal and the absolute/relative difference. A diagonal-dependent result is model uncertainty, not a reason to choose the more attractive number.

### 6.2 Footprint and conservation masks

Separate:
- source-data coverage mask;
- valid-terrain mask;
- analysis-region mask;
- proposed construction footprint;
- no-disturbance / conservation mask;
- exclusion / unknown mask.

Never convert nodata to zero. Report area by mask class. Require explicit boundary semantics (cell-centre, all-touched, or fractional coverage); fractional coverage is preferred for area accounting where feasible. Keep analysis extent and disturbed footprint as separate metrics.

### 6.3 Elevation uncertainty

Carry per-cell or per-tile vertical uncertainty with its confidence interpretation. Distinguish systematic vertical bias from spatially varying random error; do not assume independent errors when they share a datum, sensor, processing chain or control network.

At minimum, report:
- nominal cut/fill;
- conservative interval under declared bounded-error scenarios;
- sensitivity to vertical bias;
- sensitivity to grid spacing / resampling;
- sensitivity to triangulation;
- fraction of the AOI lacking valid uncertainty metadata.

Monte Carlo is acceptable only with a documented error model, deterministic seed, enough trials for convergence, and a report of distributional assumptions. A Monte Carlo interval is not a substitute for source accuracy metadata.

### 6.4 Terraced grading

Represent each grading region as an explicit surface patch with stable ID, geometry, design-surface definition, material assumptions and adjacency/breakline constraints. Detect gaps, overlaps, discontinuities and impossible transitions. Integrate each patch separately, then reconcile shared boundaries so no area is double-counted or omitted. Retaining structures, walls, ramps, drainage and foundations remain separate engineering models.

### 6.5 Independent oracle

Export identical synthetic fixtures to an independent GIS/civil-earthworks workflow. Match CRS, vertical datum, nodata, masks, cell interpretation and interpolation semantics before comparing. Record tool/version, settings and output checksums. Differences must be explained; agreement alone does not prove real-world accuracy.

## 7. Change detection and monitoring

Use multi-date products only after co-registration and quality screening. Maintain a stable reference epoch and report change with uncertainty and detection limits. For InSAR, retain interferogram/coherence, orbit, baseline, unwrapping, atmospheric correction and reference-point choices. Flag vegetation, water, steep-slope layover/shadow and low-coherence zones as unobservable/unknown.

Use EO time series to identify potential:
- land-cover conversion and vegetation disturbance;
- fire scars and post-fire recovery;
- surface-water extent and seasonal persistence;
- visible erosion, landslide-like surface changes and construction activity;
- possible coherent ground displacement requiring field verification.

Do not infer groundwater level from optical or SAR wetness signatures. Do not infer slope stability from absence of detected displacement.

## 8. Proposed benchmark acceptance gates

These are proposed research gates, not industry certification thresholds:

1. Every quantitative input has complete provenance and known units/CRS/vertical reference.
2. All nodata, cloud, layover, shadow, low-coherence and exclusion regions remain explicit.
3. Analytic synthetic surfaces reproduce known integrals within declared floating-point tolerances.
4. Both triangulations are exercised; sensitivity is reported rather than hidden.
5. Masked area and unmasked area reconcile exactly within a declared numerical tolerance.
6. Datum shifts applied consistently to terrain and design leave cut/fill invariant.
7. Bounded vertical-error scenarios produce monotonic conservative bounds.
8. Terraced patch tests prove no gaps, overlaps or double-counted shared boundaries.
9. Independent oracle comparisons use identical semantics and preserve discrepancies.
10. No output is labelled surveyed, safe, compliant or buildable solely because EO processing passed.

## 9. First practical acquisition plan for a South African candidate parcel

Do not assume a parcel or property is selected. Once an exact cadastral polygon and permission basis are available:

1. Define an AOI that includes the parcel plus its upstream catchment, downstream receiving environment and a context buffer.
2. Query Copernicus DEM GLO-30 for regional terrain screening; preserve original tiles and metadata.
3. Query Sentinel-1 time series for coherent surface-change screening and Sentinel-2/Landsat archives for land-cover, fire and water history.
4. Ask SANSA about archive coverage, higher-resolution options, licensing and costs for the AOI and time window.
5. Obtain local survey / LiDAR / UAV data and survey control before any design-level cut/fill calculation.
6. Commission geotechnical, hydrological and ecological field investigations independently of the EO screening.
7. Store all assets and processing receipts in an append-only evidence manifest; publish only derived products whose lineage is complete.

## 10. Research references

- Copernicus Data Space Ecosystem, Copernicus DEM product description and accuracy: https://dataspace.copernicus.eu/explore-data/data-collections/copernicus-contributing-missions/collections-description/COP-DEM
- ESA, Sentinel-1 mission facts and SAR applications: https://www.esa.int/Applications/Observing_the_Earth/Copernicus/Sentinel-1
- USGS, Landsat Collection 2 Surface Reflectance: https://www.usgs.gov/landsat-missions/landsat-collection-2-surface-reflectance
- SANSA, Earth Observation data and services: https://www.sansa.org.za/products-and-services/earth-observation/
- NASA, Global vegetation-height metrics from GEDI and ICESat-2: https://data.nasa.gov/dataset/global-vegetation-height-metrics-from-gedi-and-icesat-2-71ab5

## Claim ceiling

This protocol establishes an evidence-handling proposal. It does not show that any Mountainheart property has been queried, that imagery is available for a selected parcel, that any deformation exists, or that any terrain model is accurate enough for design. No real-site data has been ingested or validated.
