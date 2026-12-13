# CRPA Next — Architecture

## Design goals
1. Keep scientific calculations independent of UI and deployment.
2. Make units, coordinate reference systems, model applicability and missingness explicit.
3. Separate ingestion, spatial operations, hazard intensity, vulnerability, risk aggregation and reporting.
4. Make each assessment reproducible from a manifest.
5. Keep the core runnable on modest hardware; bound and observe expensive raster and portfolio operations.

## Target workspace

    crpa-next/
      Cargo.toml
      rust-toolchain.toml
      crates/
        crpa-domain/         typed assets, units, geometry and identifiers
        crpa-ingestion/      CSV, GeoJSON, raster metadata and source adapters
        crpa-spatial/        CRS-aware transforms, indexing and raster sampling
        crpa-hazards/        hazard-specific intensity and probability adapters
        crpa-exposure/       asset enrichment and exposure quality
        crpa-vulnerability/  versioned functions and applicability checks
        crpa-risk/           event loss, EP curves, EAL, PML and aggregation
        crpa-validation/     QA gates and empirical model validation
        crpa-provenance/     manifests, hashes and reproducibility records
        crpa-reporting/      machine-readable and human-readable reports
        crpa-api/            application service contracts
      apps/
        server/              HTTP API
        cli/                 reproducible batch workflow
        desktop/             later Tauri shell
        web/                 frontend
      models/registry/
      datasets/manifests/
      tests/fixtures/
      tests/golden/
      tests/scientific/
      tests/integration/

The first implementation creates only domain, risk and provenance crates. Other crates are added when contracts and test fixtures are ready.

## Dependency direction

- Domain has no dependency on storage, GIS libraries, network clients or UI.
- Ingestion produces typed records and source metadata.
- Spatial operations consume explicit CRS-aware geometry and raster descriptors.
- Hazard adapters produce typed intensity/probability results plus coverage diagnostics.
- Vulnerability functions consume hazard intensity and asset attributes, returning damage/loss distributions with applicability metadata.
- Risk aggregation consumes event losses or complete exceedance curves.
- Validation evaluates input quality and model performance; it does not mutate scientific outputs.
- Reporting serialises results and limitations without changing calculations.
- API, CLI, desktop and web are adapters over shared application services.

## Data flow

    Source files/providers
            |
            v
    Ingestion + source manifest
            |
            v
    Schema / CRS / coverage QA ---> quarantine + diagnostics
            |
            v
    Asset exposure model <----> Spatial engine <----> Hazard layers
            |
            v
    Hazard intensity + applicability
            |
            v
    Versioned vulnerability function
            |
            v
    Event loss / exceedance curve
            |
            v
    Risk aggregation + uncertainty
            |
            v
    Validation gates + provenance
            |
            v
    API / CLI / web / desktop / reports

## Technology choices

- Rust stable, edition 2024, workspace crates.
- Serde and format-specific libraries will be introduced when serialization contracts are defined.
- GDAL/PROJ integration is isolated behind crpa-spatial; core domain and risk crates remain testable without native GIS dependencies.
- HTTP framework and frontend stack are deferred until application service contracts are stable.
- Hugging Face Docker Spaces is the first hosted deployment target; persistent user data requires external durable storage.
- Tauri 2 is a later desktop shell reusing the same Rust crates.

## Operational constraints

The development target includes 16 GB RAM and entry-level mobile workstation graphics. Avoid requiring GPU compute. Use windowed raster processing, bounded concurrency, streaming CSV ingestion and explicit memory budgets. Do not load national-scale rasters into memory by default.

## Security and tenancy

Before multi-user deployment: proper identity and session management, per-user authorization, secrets outside source control, upload limits, content validation, audit logs, rate limits, retention policy and tenant-isolated storage. A static shared API key is not an acceptable production authentication design.


## Real-data acquisition layer

The target workspace includes a dedicated `crpa-sources` crate (or an equivalent isolated source-adapter module) between external providers and ingestion. It owns provider-specific HTTP/API contracts, authentication modes, throttling, retries, raw-response capture, schema drift detection and source retrieval manifests. It does not own scientific interpretation.

NASA POWER is the first core climate-data adapter; USGS ComCat is retained only as an optional seismic extension. Provider adapters return raw/versioned observations plus metadata; hazard modules transform these into typed intensity, event and probability records. Every adapter must work with bounded requests and recorded fixtures. Live services are integration-tested separately and are never required for deterministic unit tests.

Secrets are supplied at runtime through environment variables or a secrets manager. A free API key is still a secret and must never be stored in source code, committed files, fixtures or logs.
