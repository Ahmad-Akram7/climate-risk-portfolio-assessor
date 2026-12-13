# CRPA Next

A ground-up Rust rebuild of the Climate Risk Portfolio Assessor. The existing Python application remains intact; this is an isolated implementation track.

## License

This workspace is proprietary under the repository-level `LICENSE`. Its Cargo package metadata uses `LicenseRef-Proprietary`; third-party datasets and APIs retain their own terms.

## Principles
- Evidence before estimates: every result carries source, model, applicability and uncertainty metadata.
- No silent defaults: missing asset and hazard attributes remain missing and are reported.
- Validation is explicit: passing software tests does not establish scientific validity.
- Reproducibility: every assessment is tied to input, dataset, model and parameter identifiers.
- Honest outputs: screening results are never labelled actuarial, insurance-grade or validated without evidence.

## Current implementation
- Typed asset primitives, annual exceedance curves and provenance primitives.
- NASA POWER daily point API and USGS ComCat source adapters.
- NASA FIRMS bounded MODIS/VIIRS area API connector with runtime-only MAP_KEY.
- MCD64A1 Collection 6.1 annual burned-area QA/classification core.
- Explicit distinction between complete observations, incomplete years and water.

The MCD64A1 core does not yet download Earthdata granules or decode HDF-EOS. GIS, flood, vulnerability, API, UI and deployment work remain incomplete. See the implementation plan, the Ponytail audit and the MCD64A1 method note for release blockers and observation rules.

## Local development
Requires a stable Rust toolchain.

    cd crpa-next
    cargo test --workspace
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets

## Scientific and data governance
See docs/SCIENTIFIC_SPECIFICATION.md, docs/ARCHITECTURE.md, docs/DATA_GOVERNANCE.md, docs/DATA_SOURCE_REGISTRY.md and docs/PROBABILITY_AND_LOSS_METHODS.md.

NASA FIRMS requires a free MAP_KEY for its area API. Supply it through NASA_FIRMS_MAP_KEY at runtime. Never commit it or include it in logs. FIRMS detections are not burned-area polygons or annual fire probabilities.
