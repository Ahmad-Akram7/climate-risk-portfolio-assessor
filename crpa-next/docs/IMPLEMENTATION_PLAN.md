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


## Revised execution sequence — real-data-first

The original milestone order is refined so that data acquisition, event semantics and source quality are implemented before vulnerability or loss estimation.

### Milestone 2A — source registry and HTTP acquisition
- [x] Free-first official source registry and access requirements documented.
- [x] Historical probability and loss-method rules documented.
- [ ] Add a Rust source-adapter crate with typed source definitions, HTTP client policy, retries, rate-limit handling and secure credential injection.
- [x] Implement USGS ComCat as the first live API connector with bounded query validation and fixture parsing.\n- [ ] Run the connector against a bounded live query and verify provider response/limits.
- [ ] Add recorded response fixtures; tests must not depend on network availability.
- [ ] Add raw-response hashing, source retrieval manifests and schema-version checks.

### Milestone 2B — meteorological and hazard archives
- [x] NASA FIRMS bounded area API connector with free MAP_KEY support.
- [ ] Add ERA5 CDS request/download adapter with explicit account/terms prerequisites.
- [ ] Add NOAA IBTrACS versioned archive downloader/parser and cyclone event declustering.
- [x] Add NASA FIRMS area API adapter using free user-supplied MAP_KEY; bounded bbox/date windows; MODIS/VIIRS standard and NRT product IDs; sensor-specific CSV parsing and fixture tests.
- [ ] Add MCD64A1 collection access and valid-observation-year accounting.
- [ ] Add Copernicus GloFAS/GFM and JRC map catalogue integration.

### Milestone 3 — observed hazard history and probability
- [ ] Build a typed event catalogue with event identity, footprint, time, intensity, source and completeness metadata.
- [ ] Implement event declustering and duplicate-source reconciliation.
- [x] Implement empirical annual occurrence probability from complete-year counts with a 95% Wilson interval and stationary multi-year transformation.\n- [ ] Implement event-rate estimates for multiple events/year with completeness gates and interval estimates.
- [ ] Implement annual maxima / POT extraction and extreme-value diagnostics for gridded time series.
- [ ] Validate return-period/AEP semantics for each source before conversion.
- [ ] Report stationarity, sample-size and observation-coverage limitations.

### Milestone 4 — flood screening and vulnerability
- [ ] Register World Bank/JRC global flood depth-damage database as screening-only.
- [ ] Parse curve tables and maximum-damage values with exact taxonomy/geography.
- [ ] Require asset archetype and replacement value before financial loss.
- [ ] Keep wind/fire/heat financial loss disabled until compatible functions are sourced and evaluated.

### Release rule
A live API connector passing an HTTP test proves only that data can be retrieved. It does not validate hazard probability, vulnerability or loss. Each scientific output must pass its own data, applicability and validation gates.
