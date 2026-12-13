# Milestone 03 — Spatial Engine Foundations

**Status:** Implemented; Rust workspace tests and Clippy passed on 2026-12-13. GDAL/PROJ-backed adapters remain a follow-on integration task.

## Delivered
- New `crpa-spatial` workspace crate.
- Explicit CRS value object and EPSG:4326 RFC 7946 GeoJSON contract.
- GeoJSON FeatureCollection ingestion for Point features; explicit feature IDs required; duplicate IDs rejected; original properties retained.
- Explicit caller-supplied asset-class mapping; no inference from arbitrary properties.
- R-tree point index with inclusive axis-aligned bounding-box queries.
- In-memory north-up raster sampling with separate `Value`, `NoData`, and `OutsideCoverage` outcomes.
- Invalid dimensions, geotransforms, NoData markers, and non-finite samples are rejected or classified explicitly.
- Tests for GeoJSON parsing and CRS rejection, IDs, spatial queries, raster NoData, coverage, and implicit-reprojection refusal.

## Scientific and geometric constraints
- No coordinate transformation is performed. A non-identity source/target CRS request fails until an explicit GDAL/PROJ operation is wired.
- GeoJSON is accepted only as WGS 84 longitude/latitude (EPSG:4326), consistent with RFC 7946.
- Point indexing preserves source coordinate units. Bounding-box queries are valid in the declared CRS; distances in geographic degrees are not physical distances.
- RasterGrid is a small deterministic in-memory sampler for axis-aligned north-up grids. It is not a replacement for GDAL raster I/O, rotated affine transforms, scale/offset metadata, masks, overviews, or band selection.
- GeoPackage, arbitrary geometry types, raster file I/O, and asset-to-hazard overlays are not yet implemented.
- A sample is not a hazard estimate. No interpolation, resampling, vertical-datum conversion, or missing-data imputation occurs.

## Acceptance
- [x] Explicit CRS contract and no silent reprojection.
- [x] GeoJSON point feature ingestion.
- [x] Duplicate and missing feature-ID rejection.
- [x] R-tree spatial index and bounding-box query.
- [x] Raster sample / NoData / outside-coverage distinction.
- [x] Unit tests and Clippy through workspace CI.
- [ ] GDAL/PROJ adapter and CRS transformation.
- [ ] GeoPackage and raster file readers.
- [ ] Polygon intersection and asset-to-hazard overlay.


## CI verification

- GitHub Actions run: https://github.com/Ahmad-Akram7/climate-risk-portfolio-assessor/actions/runs/49098017689
- `cargo test --workspace`: passed.
- `cargo clippy --workspace --all-targets`: passed.
- Verification is Linux CI only; Windows local verification remains outstanding.
