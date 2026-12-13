# CRPA Next — Data Governance

## Dataset manifest

Every input dataset must record dataset ID/title/provider/version; source URL/citation and retrieval timestamp; licence and commercial/redistribution restrictions; geographic coverage; CRS/axis order; resolution/scale; temporal coverage; units and measurement convention; nodata/mask semantics; SHA-256 checksum for immutable local artefacts; preprocessing/software version; and QA notes/limitations.

A dataset with incomplete metadata may be used only in a clearly labelled exploratory workflow.

## Interpretation controls

- Global river-flood return-period layers are modelled scenarios, not complete event catalogues or asset-level damage observations.
- ERA5/ERA5-Land reanalysis represents grid-scale conditions and does not resolve every local extreme or building microclimate.
- NASA FIRMS active-fire detections are not annual burn probability, building-level intensity, or damage.
- National/district disaster assessments are not building-level validation.
- DEM-derived terrain depends on resolution, vertical datum, hydrologic conditioning and processing.

The presence of a source in the legacy repository does not certify suitability. Verify current product documentation, version, licence, units and coverage before production use.

## Spatial and temporal integrity

CRS must be explicit. Reprojection records source/target CRS and operation. Raster nodata is distinct from valid zero. Resampling must match variable semantics. Spatial resolution must be reported honestly. Temporal aggregation and timezone conventions must be recorded. Elevation comparisons require compatible vertical datums.

## Immutable run manifest

Each run records run ID/time UTC; portfolio hash/schema; dataset IDs/versions/checksums/retrieval dates; preprocessing; model IDs/versions; parameter hashes and overrides; software release/Git commit; CRS operations; random seed/sampling config; validation outcomes/claim tier; and output hashes/formats.

Corrections create a new run linked to the superseded run; they do not rewrite prior evidence.

## Licensing and privacy

Dataset licences must be checked for commercial use, derivative products, redistribution and attribution. Software licensing does not grant rights to redistribute data. Portfolio coordinates, asset values and structural details may be commercially sensitive. Hosted deployments require access controls, encryption, tenant isolation, audit logs, and retention/deletion policies. Public examples should use synthetic or appropriately licensed data.
