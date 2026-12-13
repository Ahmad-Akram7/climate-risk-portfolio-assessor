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
    cargo clippy --workspace --all-targets -- -D warnings

## Status
Milestone 1 foundation is in progress. The initial code is not a complete risk product. No hazard dataset or vulnerability model is bundled or represented as validated.

See docs/SCIENTIFIC_SPECIFICATION.md, docs/ARCHITECTURE.md, docs/DATA_GOVERNANCE.md and docs/IMPLEMENTATION_PLAN.md.
