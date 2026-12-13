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

This commit adds the adapter source and workspace registration. A successful remote compile/test/Clippy run is still required before marking the milestone accepted. Integration fixtures and versioned real hazard datasets remain outstanding.
