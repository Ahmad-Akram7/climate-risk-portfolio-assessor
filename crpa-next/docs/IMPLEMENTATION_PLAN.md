# CRPA Next — Implementation Plan

## Completed in this run
- [x] NASA FIRMS bounded area API adapter with runtime-only MAP_KEY.
- [x] MCD64A1 Collection 6.1 annual pixel QA/classification core.
- [x] Strict 12-month completeness, land/water consistency, shortened-period and special-condition handling.
- [x] Complete-year observed burned-year fraction; incomplete and water years excluded.
- [x] Deterministic tests for leap years, day-of-year/month alignment, QA and missingness.

## Remaining MCD64A1 integration
- [ ] Earthdata/LP DAAC granule discovery and authenticated download.
- [ ] HDF-EOS subdataset selection and GDAL-backed raster decoding.
- [ ] Tile mosaicking, pixel-grid alignment and spatial aggregation.
- [ ] Live authenticated acquisition test using a user-provided Earthdata token (never commit credentials).
- [ ] Independent burned-area detection/coverage QA against reference data.

## Remaining product milestones
- [ ] Integrate existing GIS capabilities into the actual crpa-next workspace.
- [ ] CSV/GeoJSON asset ingestion and end-to-end portfolio assessment.
- [ ] Flood hazard data ingestion and spatial sampling.
- [ ] ERA5 and NOAA IBTrACS historical data adapters.
- [ ] Validated vulnerability registry; keep unsupported financial loss outputs disabled.
- [ ] API, user interface, authentication, tenant isolation, durable storage and exports.
- [ ] Hugging Face Docker Space deployment.
- [ ] Tauri desktop shell after the web workflow stabilizes.
- [ ] Whole-repository Ponytail audit and fix all release-blocking findings.

## Release gates
A green Rust CI run proves build and tested software behavior only. Production release also requires live-source integration, scientific validation, security review, load testing, deployment configuration, operational monitoring, backup/restore and user acceptance. No unsupported hazard loss or future probability is to be exposed as validated.
