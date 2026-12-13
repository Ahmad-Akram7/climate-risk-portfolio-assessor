# CRPA Next

A ground-up Rust rebuild of the Climate Risk Portfolio Assessor. The existing Python application remains intact; this is an isolated implementation track.

## Principles
- Evidence before estimates: every result carries source, model, applicability and uncertainty metadata.
- No silent defaults: missing asset and hazard attributes remain missing and are reported.
- Validation is explicit: passing software tests does not establish scientific validity.
- Reproducibility: every assessment is tied to input, dataset, model and parameter identifiers.
- Honest outputs: screening results are never labelled actuarial, insurance-grade or validated without evidence.

## First milestone
This workspace establishes typed asset primitives, exceedance-curve integration and provenance manifest primitives. GIS raster IO, hazard models, calibrated vulnerability functions, API and UI follow after their interfaces and validation requirements are defined.

## Local development
Requires a stable Rust toolchain.

    cd crpa-next
    cargo test --workspace
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets

## Status
Milestone 1 foundation is in progress. The initial code is not a complete risk product. No hazard dataset or vulnerability model is bundled or represented as validated.

See docs/SCIENTIFIC_SPECIFICATION.md, docs/ARCHITECTURE.md, docs/DATA_GOVERNANCE.md and docs/IMPLEMENTATION_PLAN.md.


## Real-data strategy

CRPA Next is being developed as a free-first, real-source-driven risk engine. The candidate provider register, access requirements and limitations are documented in [DATA_SOURCE_REGISTRY.md](docs/DATA_SOURCE_REGISTRY.md). Historical probability estimation, extreme-value methods, damage-model applicability and output gates are specified in [PROBABILITY_AND_LOSS_METHODS.md](docs/PROBABILITY_AND_LOSS_METHODS.md).

The source register is a researched plan, not a claim that live connectors or datasets are already installed. The first core climate-data adapter is NASA POWER Daily Point (`crates/crpa-sources`): it requests historical daily temperature, precipitation, wind-speed and humidity series without an API key, preserves provider fill values as missing, and includes recorded-response parsing tests. The public USGS ComCat adapter is an optional seismic extension. Live NASA POWER verification and additional provider adapters remain pending. Probabilistic loss remains blocked until hazard-frequency evidence and compatible vulnerability data pass explicit validation.


### Free-source credential setup

NASA FIRMS requires a free MAP_KEY for its area API. CRPA accepts the key at runtime through the source client; do not commit it to Git, include it in screenshots, or paste it into issue reports. The connector supports bounded WGS84 area requests of 1–5 days for MODIS and VIIRS products. Detection records are not burned-area polygons or annual fire probabilities.

<!-- Formatting workflow trigger: source files are formatted in CI before validation. -->
