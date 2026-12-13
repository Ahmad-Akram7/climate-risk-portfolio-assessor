# CRPA Next — Ponytail Audit

**Audit date:** 2026-12-13  
**Target:** `crpa-next` on branch `crpa-next`  
**Verdict:** NOT PRODUCTION READY

## Scope

Reviewed all five Rust workspace crates, their manifests and tests, the workspace README and architecture/method documentation, the Rust CI workflow, and the repository's primary Python application entry points, API entry point, Dockerfile, root README, license and Python test workflow.

The archived experiments and every module under the legacy Python `src/` package were not line-by-line audited in this pass. The audit therefore covers the active Rust workspace and the main legacy deployment/security boundary, not every historical file in the repository.

## Changes made during this audit

| Finding | Change |
|---|---|
| MCD64A1 missing months could not be represented as incomplete | Missing monthly records and partial endpoint years now classify as Incomplete |
| MCD64A1 year range was hard-coded | Removed the guessed upper year bound; product availability belongs to granule discovery |
| QA bit 4 and reserved special-condition codes were not validated | Reserved bit/code checks added |
| Special-condition codes could contradict burned, unmapped or water classes | Contradictory encodings rejected |
| Public annual summaries could carry inconsistent counters | Summary invariants validated; history counters are private with getters |
| Annual summary aggregation accepted year zero | Year zero rejected |
| QA edge-case tests were incomplete | Added month-boundary, leap-year, special-condition, partial-year and year-zero tests |
| Source query errors incorrectly named ComCat | Error text made provider-neutral |
| NASA POWER response parser accepted malformed date/value shapes as missing | Returned dates are checked against the requested range; nonnumeric values are rejected |
| Rust CI formatted files before checking them | CI now checks committed formatting directly; checkout upgraded to v5 |
| CRPA Next Cargo metadata declared MIT while root LICENSE is proprietary | Workspace metadata aligned to `LicenseRef-Proprietary` |

## Release blockers

### P0 — repository access and exposure

- GitHub currently reports this repository as **public**, although the project was previously designated private.
- The available connected GitHub actions do not expose a repository-visibility update. The owner must change it in GitHub Settings → General → Danger Zone → Change repository visibility.
- Do not store provider keys, Earthdata tokens, customer portfolios or private deployment configuration in this public repository.

### P0 — this is not yet an executable application

The Rust workspace currently contains libraries only:

- `crpa-domain`
- `crpa-risk`
- `crpa-provenance`
- `crpa-sources`
- `crpa-hazards`

There is no CRPA Next CLI, HTTP server, web frontend, desktop app, user/session system, durable job queue, tenant isolation, database/object storage, or report/export application service. The existing root Dockerfile starts the legacy Python Streamlit application; it does not build or run CRPA Next. There is no CRPA Next Hugging Face Docker Space configuration.

### P0 — reproducible Rust builds

- `crpa-next/Cargo.lock` is absent.
- CI currently resolves dependencies without a committed lockfile. Generate and commit the lockfile, then enforce `cargo test --locked` and `cargo build --locked` in CI.

### P0 — real geospatial and hazard ingestion is incomplete

- The MCD64A1 implementation is a deterministic QA/classification core only. It does not discover or download Earthdata granules, authenticate, decode HDF-EOS subdatasets, validate granule filename day-of-year, mosaic tiles, align grids, or sample portfolio assets.
- NASA FIRMS is an API adapter, not an annual burned-area probability source. A live request has not been verified because no MAP_KEY was configured.
- NASA POWER and ComCat adapters have fixture coverage; live provider integration and rate-limit/retry behavior remain unverified.
- The existing GDAL-backed geodata and spatial crates are in a separate root Cargo workspace. They are not members of `crpa-next`; their relative dependencies point to the root Rust crates. Integration requires an explicit migration/adaptation rather than assuming the code is already part of the new app.

### P0 — scientific provenance and probability gating

- `crpa-provenance` validates caller-supplied SHA-256 strings but does not yet compute hashes or define canonical serialization. A manifest is not yet a reproducible evidence chain.
- `AnnualOccurrenceEstimate::from_complete_year_counts` accepts a caller-supplied boolean for completeness assessment. A production pipeline should require a structured completeness evidence object produced by catalogue QA, not an unchecked boolean.
- The MCD64A1 observed burned-year fraction is a historical mapped-burn frequency over strictly classified years. It is not, by itself, a calibrated future annual probability, fire intensity, damage ratio or financial loss.
- No validated wind, wildfire or heat vulnerability functions are integrated into CRPA Next. Unsupported financial loss outputs must remain disabled.

### P0 — production operations and security

Before multi-user deployment, implement and test:
- real authentication and authorization, tenant-isolated records and object storage;
- upload validation, size limits, malware/content checks and safe parsing;
- durable jobs, retries, cancellation, quotas and rate limiting;
- secrets management and credential redaction;
- audit logs, retention/deletion, backup/restore and disaster recovery;
- monitoring, error reporting, alerting, health/readiness checks and incident procedures;
- load, concurrency, resource and failure-mode tests.

The legacy Python API currently uses process-local in-memory jobs and rate limits. Its API-key authentication is optional and returns an open development identity when no key is configured. Those are explicit development shortcuts, not a production multi-tenant security model.

## Scientific review

An independent research agent reviewed the MCD64A1 core against the official LP DAAC Collection 6.1 user guide and Earth Engine catalogue. Its first pass identified the missing-month, year-bound, reserved-bit/special-code and public-summary issues. Those were addressed, and a follow-up pass confirmed the principal QA and strict-denominator rules while identifying year-zero acceptance; year zero was then rejected and regression tests were added. The third independent review found no remaining concrete correctness defects in the reviewed MCD64A1 logic. It identified three low-severity test-coverage gaps (classifier year-zero regression, reserved-code 6/7 matrix, and malformed annual-summary/duplicate-year cases); those tests were added in commit 641307551852545aa7d3fb8fa64e1678c0ca26a3. CI for that final test-only patch is pending.

The strict annual statistic is:

`complete pixel-years with at least one valid mapped burn / complete observed land pixel-years`

Water and incomplete years are excluded from both numerator and denominator. Report all four counts (complete, burned, incomplete, water) with the fraction. The core deliberately treats shortened-period years as incomplete even when a valid positive mapped burn is retained in the monthly counter; this is a conservative full-year denominator policy.

## CI and acceptance gates

A successful Rust CI run establishes only formatting, unit-test and Clippy status for the current source. It does not establish live API availability, scientific validation, security, deployability or production readiness.

Release is blocked until:
1. repository visibility and licensing are confirmed;
2. a Cargo.lock is committed and locked builds pass;
3. geodata, real source acquisition and asset ingestion are integrated;
4. end-to-end portfolio assessment and reports exist;
5. provenance hashes are computed and completeness evidence is enforced;
6. applicable vulnerability models are validated or loss outputs remain disabled;
7. API/UI, auth, storage, deployment and operational controls are implemented;
8. independent scientific, security and user acceptance reviews pass.

## Official MCD64A1 references

- LP DAAC product: https://lpdaac.usgs.gov/products/mcd64a1v061
- Collection 6.1 User Guide: https://lpdaac.usgs.gov/documents/1006/MCD64_User_Guide_V61.pdf
- MODIS/061/MCD64A1 catalogue: https://developers.google.com/earth-engine/datasets/catalog/MODIS_061_MCD64A1
