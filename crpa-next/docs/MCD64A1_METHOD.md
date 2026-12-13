# MCD64A1 Collection 6.1 — annual burned-area observation rules

## Product and temporal coverage

NASA/LP DAAC MCD64A1 Collection 6.1 is a global monthly 500 m burned-area product. Monthly granules include Burn Date, Burn Date Uncertainty, QA, First Day and Last Day layers. Burn Date is the ordinal day of year: 1–366 means a mapped burn, 0 means unburned, -1 means unmapped and -2 means water. Product DOI: https://doi.org/10.5067/MODIS/MCD64A1.061.

The collection's actual temporal availability is determined from granule/product metadata. Do not use a guessed fixed upper year bound. Partial endpoint years and years with missing monthly granules are incomplete, not unburned.

## Strict complete-year classification

The CRPA hazard core accepts the available unique monthly records for a pixel-year. Missing months yield Incomplete; duplicate months, invalid month values, invalid BurnDate values, year mismatch and contradictory QA encodings are errors.

For a complete land year:
- QA bit 0 must identify land for every month.
- QA bit 1 (valid data) must be set.
- QA bit 2 (shortened mapping period) must be clear.
- A positive Burn Date must fall within the calendar month represented by that granule.
- An unburned month (Burn Date = 0) is accepted only when QA bits 5–7 (special-condition code) are zero.
- Unmapped, invalid, shortened, special-condition unburned, mixed land/water, or missing months make the pixel-year incomplete.
- Twelve water months classify as water, not unburned land.
- QA bit 4 is reserved and must be zero.
- QA bits 5–7 codes 6–7 are reserved and rejected. Nonzero special-condition codes on burned, unmapped or water pixels are contradictory and rejected.

QA bit 3 (contextual relabelling) does not invalidate an otherwise valid observation. A positive Burn Date with valid-data bit set but a shortened mapping period is retained in burned_months as observed evidence, but the year remains Incomplete under the strict full-year denominator policy. Positive dates with valid-data bit clear are not counted as valid mapped burns.

## Frequency statistic

For one pixel:

observed burned-year fraction = complete pixel-years with at least one mapped burn / complete observed land pixel-years

Water and incomplete years are excluded from both numerator and denominator. Report complete_years, burned_years, incomplete_years and water_years with the fraction. This is a historical mapped-burn frequency, not automatically a future annual probability. Trend, stationarity, detection error, spatial dependence and observation completeness must be assessed before probabilistic interpretation. It is not a fire perimeter, fire intensity, damage ratio or financial loss.

## Scope and limitations

The current Rust implementation contains the deterministic QA/classification core and fixture tests. It does not yet discover or download Earthdata granules, decode HDF-EOS files, validate filename day-of-year against the 22 official month-start values, mosaic tiles, align grids, calculate portfolio burn exposure, or estimate calibrated future probability. Those remain separate integration tasks. MCD64A1's 500 m resolution and algorithmic omission/commission errors, particularly for small or low-severity burns, must be considered.

## Official references

- LP DAAC MCD64A1 Collection 6.1 product page: https://lpdaac.usgs.gov/products/mcd64a1v061
- MCD64A1 Collection 6.1 User Guide: https://lpdaac.usgs.gov/documents/1006/MCD64_User_Guide_V61.pdf
- MODIS/061/MCD64A1 Earth Engine catalogue and QA bit definitions: https://developers.google.com/earth-engine/datasets/catalog/MODIS_061_MCD64A1
