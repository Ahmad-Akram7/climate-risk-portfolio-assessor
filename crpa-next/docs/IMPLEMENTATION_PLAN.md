# CRPA Next — Implementation Plan

## Milestone 0 — specification and architecture
**Status:** baseline recorded.
- [x] Scientific scope and assessment tiers documented.
- [x] Domain boundaries and target workspace documented.
- [x] Data governance and no-data policy documented.
- [x] First vertical slice defined.

## Milestone 1 — Rust foundation
**Status:** initial implementation committed; build verification pending.
- [x] Workspace and stable toolchain declaration.
- [x] Validated WGS84 point and asset domain types.
- [x] Optional exposure attributes remain explicit.
- [x] Exceedance curve validation and trapezoidal EAL integration.
- [x] Provenance manifest primitives.
- [ ] Run formatter, Clippy and unit tests in CI.
- [ ] Add canonical serialization and cryptographic hash implementation.
- [ ] Add typed units and currency-safe aggregation.

**Acceptance:** clean build; deterministic unit tests; malformed coordinates, values, currencies, curves and hashes rejected; no implicit risk-curve extrapolation.

## Milestone 2 — exposure and spatial engine
- CSV import with schema mapping and row-level diagnostics.
- CRS identification and explicit coordinate transformation.
- Geometry validity, duplicate IDs and coordinate range checks.
- Raster metadata inspection and windowed point sampling.
- Coverage states distinguish valid, nodata, outside footprint and failure.
- Reproducible fixture tests against known raster samples.

**Acceptance:** every input row accounted for; no silent row loss; nodata never becomes zero; CRS transformations have control-point tests.

## Milestone 3 — flood screening vertical slice
- Register flood dataset metadata and checksum.
- Verify depth units, return-period semantics, CRS and nodata.
- Extract per-asset flood intensity and coverage.
- Implement transparent screening output first.
- Add vulnerability only after source, applicability and parameters are documented.
- Generate per-asset calculation trace and CSV/GeoJSON export.

**Acceptance:** synthetic fixtures reproduce expected values; unsupported assets and missing data are flagged; report includes dataset and model provenance.

## Milestone 4 — vulnerability registry
- Versioned model definitions and parameter sources.
- Explicit archetype and geography applicability.
- Experimental/screening/calibrated/validated lifecycle.
- Calibration and independent validation datasets.
- Model cards, uncertainty and licensing checks.

**Acceptance:** no model can be promoted to validated without required evidence and independent test results.

## Milestone 5 — probabilistic risk
- Event-set schema and annual rate semantics.
- Loss-exceedance curves with explicit endpoints and tail methods.
- AAL, PML and event-loss aggregation.
- Event dependence and portfolio accumulation.
- Monte Carlo uncertainty with reproducible seeds.

**Acceptance:** analytic benchmark fixtures, convergence checks, dependence tests and complete provenance.

## Milestone 6 — validation centre
- Input/data QA and freshness.
- Hazard performance against observations.
- Vulnerability damage-state performance.
- Loss performance and out-of-sample evaluation.
- Reproducibility and numerical stability.

**Acceptance:** reports separate software correctness from scientific validity and show failed/insufficient evidence.

## Milestone 7 — user interface and delivery
- Engineering interface with real loading, empty, error and validation states.
- Portfolio map, asset table, hazard layers, calculation trace and export.
- Accessible contrast, keyboard operation and responsive layouts.
- No placeholder KPI cards, fake charts or nonfunctional controls.

## Milestone 8 — API, deployment and desktop
- Stable API contracts and authentication.
- Docker image and Hugging Face Docker Space.
- External persistent storage and backup policy.
- Tauri 2 desktop shell after web workflow is stable.

## Release gates

A release passes build, formatting, lint, unit, integration and golden tests. Scientific outputs additionally require data QA, model applicability and validation gates. Passing CI alone does not establish scientific validity.
