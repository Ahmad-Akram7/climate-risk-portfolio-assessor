# Milestone 04 — GDAL/PROJ File Adapter

## Implementation added

The `crpa-geodata` crate introduces a GDAL-backed boundary for:

- Raster metadata inspection for an explicitly selected one-based band.
- Raw cell sampling using the inverse of the full six-parameter affine transform.
- Explicit NoData and outside-coverage outcomes.
- Metadata exposure for scale and offset without silently applying either.
- Explicit coordinate transformation from caller-supplied source and target WKT through PROJ.
- GeoPackage layer inventory and GeoJSON FeatureCollection extraction with stable FIDs and properties.

## Scientific and operational constraints

- The caller remains responsible for assigning hazard measure, units, temporal basis, source identity, version and license.
- Raw raster values are not automatically converted to physical values. Band scale/offset are exposed but not applied.
- No interpolation, resampling, NoData imputation, geometry repair or implicit CRS conversion is performed.
- GeoPackage geometries are returned in the layer's native CRS. CRS metadata must be retained alongside the output.
- The file adapter is an I/O boundary, not a hazard model or vulnerability function.
- Runtime builds require a compatible GDAL installation and development headers. The Docker image must install GDAL runtime/development packages before compiling.

## Verification status

- GitHub Actions: https://github.com/Ahmad-Akram7/climate-risk-portfolio-assessor/actions/runs/49099360064
- `cargo test --workspace`: passed.
- `cargo clippy --workspace --all-targets`: passed.
- CI installs the GDAL development runtime before compiling. The Rust GDAL binding is pinned to the 0.19 series to match the runner's GDAL 3.12 installation.
- These checks validate compilation and existing unit tests. They do not establish scientific validity or verify results against production hazard rasters.

Integration fixtures and versioned real hazard datasets remain outstanding. The GeoPackage adapter converts common scalar fields to JSON-native values; uncommon GDAL field types are retained as debug-formatted strings and require a typed mapping pass before being used in quantitative workflows.
