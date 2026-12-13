# Milestone 05 — Flood hazard integration

## Reference dataset profile

The first reference profile is the JRC Global River Flood Hazard Maps v2.1 Earth Engine collection:

- Collection ID: `JRC/CEMS_GLOFAS/FloodHazard/v2_1`.
- Global riverine inundation mapping, nominal 90 m pixels.
- Seven depth bands: RP10, RP20, RP50, RP75, RP100, RP200, RP500.
- Depth units: metres.
- Auxiliary permanent-water and spurious-depth-category layers are kept separate from depth.
- Official catalogue: https://developers.google.com/earth-engine/datasets/catalog/JRC_CEMS_GLOFAS_FloodHazard_v2_1

The checked-in profile at `data/catalog/jrc-cems-glofas-v2.1.json` is a metadata template, not a downloaded or verified data asset. It intentionally leaves exported band indexes, local path, and checksum unset. Those values must be populated from the actual export and file.

## Implemented ingestion contract

`crpa-geodata::FileHazardLayer` now:

1. Requires caller-declared hazard family, measure, unit, source, version, license, and temporal basis.
2. Rejects measure/hazard mismatches, non-canonical units, incomplete provenance, and invalid temporal metadata.
3. Inspects raster CRS and affine transform with GDAL.
4. Transforms WGS84 asset longitude/latitude to raster CRS using PROJ with traditional GIS axis order.
5. Samples the containing cell (nearest containing cell, no interpolation).
6. Preserves Value, NoData, and OutsideCoverage as separate states.
7. Checks raw sampled values against the declared measure's supported domain.
8. Records the SHA-256 digest of the primary raster file with each sample.

Scale and offset metadata are exposed but not applied. A source-specific scale/offset conversion must be explicitly implemented and documented before data with non-unit scaling can be interpreted as physical depth.

## Acquisition and registration procedure

1. Export the selected depth band(s) from the official Earth Engine collection to GeoTIFF/COG. Keep each return period as a separate raster unless the exported multiband order is explicitly verified.
2. Run `gdalinfo` on each export. Record CRS, pixel size, dimensions, NoData, band descriptions, scale and offset.
3. Set the actual one-based band index and local path in the profile/ingestion configuration.
4. Record the exact source release, export parameters, license/attribution text, retrieval date and SHA-256.
5. Register each return period as a separate layer with `TemporalBasis::ReturnPeriod { years }`. Do not silently convert a return period into annual exceedance probability or annualized loss.
6. Run local fixture checks and compare sample locations against independent GIS inspection before operational use.

## Applicability limitations

- This is a modelled river-flood hazard surface, not an observed event footprint.
- It is not a substitute for pluvial, coastal, drainage-capacity, or local hydraulic modelling.
- Nominal 90 m resolution does not resolve individual buildings, road kerbs, local defenses, or detailed urban drainage.
- Auxiliary permanent-water and spurious-depth masks must be inspected and handled as separate data layers; they must not be interpreted as flood depth.
- No real raster has been bundled or empirically validated in this milestone. The profile is ready for an exported asset, but source-data registration remains pending.

## Verification

- Latest passing CI run: https://github.com/Ahmad-Akram7/climate-risk-portfolio-assessor/actions/runs/49102053205
- `cargo test --workspace`: passed, including hazard metadata and duplicate asset-batch checks.
- `cargo clippy --workspace --all-targets`: passed.
- A passing CI result validates software checks only; it does not validate the JRC model or any local hazard result.

## Remaining acceptance gates

- Export and register at least one actual JRC depth raster.
- Verify exported band index, CRS, NoData, scale/offset, and checksum against the source file.
- Add GDAL-generated raster fixtures covering WGS84-to-raster transformation, valid cell sampling, NoData, and outside coverage.
- Compare representative samples with an independent GIS read.
- Add source-specific attribution and data release metadata to the populated manifest.
