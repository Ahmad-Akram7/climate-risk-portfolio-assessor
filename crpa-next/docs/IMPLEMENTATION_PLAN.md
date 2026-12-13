# CRPA Next — Implementation Plan

## Completed in this run
- [x] NASA FIRMS bounded area API adapter with runtime-only MAP_KEY.
- [x] MCD64A1 Collection 6.1 annual pixel QA/classification core.
- [x] Missing months and partial endpoint years represented as incomplete, never as unburned.
- [x] QA bit 4 and reserved special-condition codes validated; bit 3 relabel flag preserved as non-invalidating.
- [x] Annual summary invariants validated before observed frequency aggregation.
- [x] NASA POWER response dates and value types validated.
- [x] Source query error messages made provider-neutral.
- [x] CI formatting check now checks committed source instead of formatting the working tree first.

## Remaining MCD64A1 integration
- [ ] Earthdata/LP DAAC granule discovery and authenticated download.
- [ ] HDF-EOS subdataset selection and GDAL-backed raster decoding.
- [ ] Validate filename day-of-year against official month-start values.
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
- [x] Ponytail audit completed; release blockers are documented in docs/PONYTAIL_AUDIT.md.
- [ ] Resolve all P0 production blockers listed in the audit.

## Release gates
A green Rust CI run proves build and tested software behavior only. Production release also requires live-source integration, scientific validation, security review, load testing, deployment configuration, operational monitoring, backup/restore and user acceptance. No unsupported hazard loss or future probability is to be exposed as validated.
