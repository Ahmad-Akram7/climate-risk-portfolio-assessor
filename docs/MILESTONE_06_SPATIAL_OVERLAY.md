# Milestone 06 — Polygon-to-asset spatial overlay

## Implemented contract

The `crpa-spatial` crate now supports a GeoJSON polygon overlay path:

- `parse_geojson_polygons` accepts RFC 7946 FeatureCollections with Polygon and MultiPolygon features.
- Every feature must have a stable, unique source ID.
- Rings must be closed and contain at least four coordinate positions.
- Coordinates must be finite WGS84 longitude/latitude values.
- Original feature properties are retained.
- `overlay_points_on_polygons` emits deterministic point/polygon pairs in input order.
- Overlapping polygons intentionally produce multiple assignments.
- Exterior and interior-hole boundaries are treated as polygon boundaries; points strictly inside holes are excluded from that polygon.

## Scientific and computational constraints

This first implementation is a planar point-in-ring test over longitude/latitude coordinates. It is intended for local or regional overlays only. It is not a geodesic topology engine and does not handle antimeridian-crossing geometries as a special case. Large-area, precision cadastral, invalid/self-intersecting, or topology-sensitive datasets must be normalized and processed in an appropriate projected CRS with a topology-aware geometry engine before use.

The overlay does not repair geometries, infer CRS, reproject coordinates, resolve overlaps, or select a single administrative unit. A point on a shared boundary can match more than one polygon. Downstream assessment logic must preserve that ambiguity or apply an explicit, documented assignment policy.

## Verification

- Unit tests cover Polygon and MultiPolygon parsing, polygon holes, boundary inclusion, overlapping polygons, open-ring rejection, and duplicate-ID rejection.
- GitHub Actions run: https://github.com/Ahmad-Akram7/climate-risk-portfolio-assessor/actions/runs/49103897621
- `cargo test --workspace`: passed.
- `cargo clippy --workspace --all-targets`: passed.

## Remaining work

1. Add GDAL-generated GeoTIFF and GeoPackage integration fixtures.
2. Add projected-CRS polygon overlay and geometry validity checks through GDAL/GEOS.
3. Add spatial join benchmarks for realistic portfolio sizes.
4. Connect polygon assignments to asset-level exposure records without collapsing many-to-many relationships.
5. Validate representative overlay results against an independent GIS implementation.
