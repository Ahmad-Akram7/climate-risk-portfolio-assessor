# CRPA Next — Architecture

## Principles

- Rust-first computation shared by server, CLI, and future Tauri desktop client.
- Deterministic domain logic separated from I/O and presentation.
- Explicit CRS, units, nodata, provenance, and model applicability.
- CPU-only operation; bounded memory and chunked raster processing.
- No hidden defaults or untraceable model selection.

## Logical flow

    Web UI / Tauri UI / CLI
              |
       Application API
              |
      Assessment Orchestrator
              |
      +-------+--------+-----------+
      |                |           |
    Exposure         Hazard    Vulnerability
      |                |           |
      +----------------+-----------+
                       |
                  Risk Engine
                       |
             Validation & Claim Gate
                       |
              Reports / Maps / Exports

## Planned workspace

| Crate | Responsibility |
|---|---|
| crpa-domain | shared types, units, invariants, errors |
| crpa-ingestion | CSV/GeoJSON/GPKG import and schema validation |
| crpa-spatial | CRS transforms, spatial index, raster sampling |
| crpa-hazards | hazard data contracts and intensity extraction |
| crpa-exposure | asset registry and exposure intersection |
| crpa-vulnerability | versioned function registry and applicability |
| crpa-risk | event loss, aggregation, uncertainty and EP calculations |
| crpa-validation | data, model, numerical and regression gates |
| crpa-provenance | immutable run manifests and hashes |
| crpa-reporting | reports, tables, exports and calculation trace |
| crpa-api | transport-independent application services |

Apps planned: server, CLI, Tauri desktop, and React/TypeScript frontend.

## Data flow

1. Import and preserve original portfolio fields.
2. Validate schema, IDs, coordinates, CRS, units, currencies, geometry and duplicates.
3. Create an assessment manifest.
4. Resolve hazard datasets by coverage and version.
5. Sample/intersect hazards while preserving nodata masks.
6. Resolve vulnerability functions against asset attributes and applicability.
7. Compute only outputs allowed by the evidence gate.
8. Run numerical/scientific validation.
9. Record input, dataset, model, parameter, software and output hashes.
10. Generate maps and reports with limitations visible.

## Technology decisions

Rust stable, edition 2024. Axum (or equivalent), Serde, GDAL/PROJ-backed spatial adapters, SQLite for local use and Postgres/PostGIS for hosted multi-user use are candidates. React/TypeScript web UI; Tauri 2 later. Exact dependencies are deferred until compatibility and licensing tests.

## Operations and security

Large rasters must be windowed/chunked. Jobs need bounded concurrency, cancellation and progress. Hosted multi-user operation requires authentication, authorization, tenant isolation, upload limits, safe temporary-file handling, encryption, retention policy and audit logging. No secrets or private portfolios in source control. Docker should run non-root with health checks and external persistent storage.
