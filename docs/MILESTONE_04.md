# Milestone 04 — Hazard Data Engine Contracts

**Status:** Core hazard-layer contracts and in-memory sampling adapter implemented. GDAL/PROJ file adapters are not yet implemented.

## Delivered

- New `crpa-hazards` workspace crate.
- Typed measures for flood depth/velocity, wind gust, air temperature, wildfire burn probability, landslide susceptibility, standardized precipitation index, and seismic PGA.
- Exact canonical-unit contracts; no silent unit conversion.
- Hazard-family / measure compatibility checks.
- Explicit temporal semantics: observed date range, return period, annual exceedance probability, conditional scenario, or static susceptibility.
- Required source ID, dataset version, license declaration, layer ID, and CRS.
- Raster CRS equality check against metadata.
- Provenance-preserving sample observations.
- Distinct `Value`, `NoData`, and `OutsideCoverage` states; missing coverage is never converted to zero.
- Physical-domain checks for non-negative intensity measures and [0, 1] probability/susceptibility measures.

## Scientific constraints

- A return-period layer is a scenario surface, not a complete event catalogue and not an annual loss estimate.
- Return period and annual exceedance probability are represented as separate metadata alternatives. No conversion or event-independence assumption is applied.
- Landslide susceptibility is not treated as annual probability.
- Wildfire burn probability is not equivalent to active-fire detections or building damage probability.
- Raster values are sampled as stored. No interpolation, resampling, unit conversion, scale/offset application, or NoData imputation is performed.
- Coordinates passed to `sample_at` must already be in the raster CRS. The current spatial crate does not yet transform coordinates.
- The date validator checks ISO date shape and ordering; it does not perform full calendar validation.
- A sampled hazard intensity is not a vulnerability result, damage estimate, AAL, PML, or validated risk claim.

## Deferred

- GDAL raster file readers and metadata extraction.
- PROJ-backed coordinate transformation.
- GeoPackage ingestion and arbitrary geometry overlay.
- Rotated affine transforms, raster masks, scale/offset, overviews, and multi-band selection.
- Hazard dataset download, caching, checksum registry, and license-policy enforcement.
- Hazard-specific interpolation or resampling, which must be separately specified and validated.

## Acceptance

- [x] Typed hazard measure and unit contracts.
- [x] Hazard-family compatibility validation.
- [x] Explicit temporal basis.
- [x] Layer provenance requirements.
- [x] CRS consistency between layer metadata and raster.
- [x] Provenance-preserving sampling output.
- [x] NoData and outside-coverage remain distinct.
- [x] Physical-domain checks and automated tests.
- [ ] GDAL/PROJ-backed raster/vector I/O.
- [ ] Integration tests using versioned real hazard datasets.

## CI verification

Pending GitHub Actions run for this milestone. Do not treat the milestone as verified until the workspace test and Clippy jobs pass.
