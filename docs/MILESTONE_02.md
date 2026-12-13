# Milestone 02 — Portfolio Ingestion and Spatial Contracts

**Branch:** crpa-next  
**Status:** Implemented; Linux CI passed on the current branch head.

## Scope delivered

- CSV portfolio ingestion with required asset_id, latitude, longitude, and asset_class fields.
- Explicit source CRS metadata. Initial adapter accepts WGS 84 / EPSG:4326 only; no implicit reprojection.
- Typed parsing for optional replacement value/currency, structural system, year, storeys, first-floor elevation, and vertical datum.
- Row-level rejection with row number, field, and reason; malformed optional values are not silently discarded.
- Duplicate asset IDs rejected while retaining the first valid record.
- Unknown input fields preserved as source attributes for traceability.
- Import summary with rows read, accepted/rejected records, warnings, and acceptance rate.
- Unit tests for valid imports, invalid coordinates, duplicates, missing optional values, currency pairing, schema requirements, and acceptance rate.

## Input contract

Required headers: asset_id, latitude, longitude, asset_class.

Supported asset classes: residential, commercial, industrial, transport_infrastructure, utility_infrastructure, other.

Optional headers: replacement_value, currency, structural_system, year_built, storeys, first_floor_elevation_m, vertical_datum.

The source CRS must be declared by the caller. EPSG:4326 is currently supported. Other coordinate systems must be transformed upstream using a declared, auditable operation before import. Latitude/longitude are never guessed from projected coordinate pairs.

## Known limitations

- CSV only; GeoJSON, GeoPackage and raster sampling are not part of this milestone.
- EPSG:4326 only; projected CRS transformation is deferred to the spatial crate.
- Currency syntax is checked as three uppercase letters, not against a live ISO registry.
- No geocoding, coordinate swapping, automatic asset-class inference, or silent default values.
- Accepted records are syntactically and domain-valid; this is not proof of positional accuracy or scientific suitability.

## Acceptance

- [x] Required schema and field validation.
- [x] Explicit CRS contract.
- [x] Duplicate ID detection.
- [x] Optional-value handling and currency pairing.
- [x] Row-level error reporting.
- [x] Original input attributes retained.
- [x] CI tests and Clippy pass on the updated workspace.
- [ ] Windows 10 and Linux local build verification.
