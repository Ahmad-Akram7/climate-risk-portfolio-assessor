# CRPA Next — Data Governance

## Dataset registration

Every external dataset must have a manifest containing:
- stable dataset ID, title, provider and contact;
- source URL and retrieval timestamp;
- provider version, release date and checksum;
- licence and redistribution restrictions;
- geographic coverage and known exclusions;
- spatial resolution, temporal resolution and reference period;
- CRS, axis order, units and vertical datum where relevant;
- nodata encoding and mask semantics;
- variable definitions, processing history and quality flags;
- intended use, known limitations and citation.

A dataset is not eligible for an assessment merely because it can be downloaded or opened.

## Candidate source families and caveats

| Source family | Potential use | Required caution |
|---|---|---|
| JRC/Copernicus global river-flood maps | River-flood depth/intensity scenarios at documented return periods | Verify product version, return-period definitions, local coverage, nodata and depth units |
| ERA5 / ERA5-Land | Historical meteorological context and derived climate indicators | Coarse grid relative to assets; derived metrics require reproducible processing |
| NASA FIRMS | Active-fire observations | Detections are not annual burn probability, fire intensity or asset damage |
| GEM seismic products | Ground-motion context | Verify measure, reference site condition, return period and licence |
| WorldCover / land-cover products | Land-cover and exposure context | Classification error and date mismatch matter |
| DEM products such as Copernicus GLO-90 | Terrain derivatives and screening | Vertical datum, voids, resolution and local terrain representation matter |
| Pakistan PDNA / district aggregates | Contextual impact comparison | Not asset-level calibration or independent validation of building vulnerability |

This table is a candidate register, not confirmation that any specific file is installed, current, complete or licensed for redistribution.

## Nodata and coverage policy

Each extraction classifies every asset into a relevant coverage state:
- valid observation;
- source nodata;
- outside source footprint;
- masked by quality flag;
- coordinate/CRS failure;
- extraction failure.

Only valid observations enter a hazard calculation. Unknown coverage is not converted to zero intensity. Reports show counts and, where replacement values are known, value-weighted coverage.

## Reproducibility and storage

Do not commit large rasters, credentials, personal data or licensed data without redistribution permission. Store dataset manifests and small synthetic test fixtures in Git. Keep source datasets in controlled object storage or documented provider locations.

For each assessment record input and parameter hashes, dataset versions/checksums, model version, software commit, random seed, execution timestamp and output hash. Define canonical serialization before calculating hashes.

## Privacy and security

Asset files may contain commercially sensitive locations and valuations. Minimise collection, encrypt at rest and in transit, restrict access by tenant, define deletion/retention controls, and redact sensitive values from logs. Synthetic fixtures must not be derived from identifiable customer portfolios.
