# Milestone 01 — Rust Domain Foundation

**Branch:** crpa-next  
**Status:** Initial scaffold committed; not an end-user assessment product.

## Objective

Establish a dependency-light Rust workspace and encode core data invariants before geospatial or hazard calculations.

## Included

- Cargo workspace and pinned Rust toolchain.
- crpa-domain types for WGS84 points, money, assets and hazard intensities.
- Explicit hazard families, evidence states, claim tiers and validation outcomes.
- Unit tests for coordinate bounds, finite values, currency amounts, vertical datum and probabilistic claim gating.
- Scientific specification, architecture, data governance and model validation baseline.

## Acceptance

- [x] Workspace and domain crate structure.
- [x] Core input invariants encoded.
- [x] Floor elevation requires declared vertical datum.
- [x] Annualized/exceedance claims distinguished from screening/scenario outputs.
- [x] Scientific and provenance requirements documented.
- [ ] Run cargo fmt --all -- --check.
- [ ] Run cargo test --workspace in CI.
- [ ] Add Rust CI workflow.
- [ ] Compile on Windows 10 and Linux.

## Next milestone

Milestone 02 — Portfolio ingestion and spatial contracts: typed CSV import, schema mapping, duplicate detection, explicit CRS, geometry validation and auditable import report. Hazard scoring remains out of scope until ingestion and spatial contracts pass tests.
