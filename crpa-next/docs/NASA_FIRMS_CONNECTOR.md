# NASA FIRMS connector

## Access

Request a free NASA FIRMS MAP_KEY from https://firms.modaps.eosdis.nasa.gov/api/map_key/. Supply it to `FirmsClient::new` from a runtime secret store or environment variable. Never hardcode it, commit it, log the credential-bearing URL, or include it in diagnostics.

## Supported endpoint

The connector uses the official FIRMS area CSV API:

- Latest data: `/api/area/csv/{MAP_KEY}/{SOURCE}/{WEST,SOUTH,EAST,NORTH}/{DAY_RANGE}`
- Historical data: `/api/area/csv/{MAP_KEY}/{SOURCE}/{WEST,SOUTH,EAST,NORTH}/{DAY_RANGE}/{YYYY-MM-DD}`

The API permits day ranges of 1–5 days. CRPA restricts bbox coordinates to ordered WGS84 bounds and at most 60 degrees in either dimension. This avoids accidental world-scale requests; large regions should be tiled deliberately and cached.

Supported product IDs include MODIS_SP, MODIS_NRT, VIIRS_NOAA20_SP, VIIRS_NOAA20_NRT, VIIRS_NOAA21_NRT, VIIRS_SNPP_SP and VIIRS_SNPP_NRT.

## Interpretation

The adapter preserves the sensor-specific fields (MODIS brightness/bright_t31 and VIIRS bright_ti4/bright_ti5) rather than treating them as interchangeable. Confidence is retained as text because MODIS and VIIRS encode it differently. FRP is stored as MW when provided by the source.

A hotspot is a satellite fire detection, not a fire perimeter, burned-area estimate, ignition count, annual burn probability, or asset damage estimate. Use standard-processing products for historical analysis where available; retain the product version and sensor. NRT data is for monitoring and must not silently replace the consistent historical record.

## Implementation status

- [x] Bounded area request builder and validation.
- [x] MAP_KEY runtime injection; credential omitted from errors and metadata.
- [x] CSV parsing fixtures for VIIRS and MODIS schemas.
- [x] Tests for bbox/date/day-range validation and malformed response handling.
- [ ] Live API verification with the user's own MAP_KEY.
- [ ] Data-availability lookup and automatic pagination/tiling for long historical periods.
- [ ] Event clustering, valid-observation denominator and annual burn-frequency model.
