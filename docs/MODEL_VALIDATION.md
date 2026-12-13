# CRPA Next — Model Validation Protocol

Passing software tests does not validate a scientific model. Empirical validation is a separate release gate.

## Validation layers

### Input/data
Schema, types, units, ranges, missingness, duplicate IDs, geometry validity, CRS, spatial coverage, raster nodata/alignment, freshness, licence, checksum and provenance.

### Hazard
Compare estimates with independent observations or authoritative references. Select metrics appropriate to the target: bias, MAE/RMSE, event detection/false alarm, spatial residuals, calibration. Stratify by geography, season, intensity and coverage. Quantify resolution mismatch and observation uncertainty.

### Vulnerability
Use observed damage/loss matched to hazard intensity and asset attributes. Separate calibration and holdout data. Report sample size, class balance, uncertainty, residuals, baseline comparisons and applicability limits. Document selection bias and missing-not-at-random data.

### Consequence/portfolio
Compare predictions with independent observations at compatible asset/event and currency/valuation scales. Assess event and portfolio error, spatial dependence, aggregation and tail behaviour. District aggregates alone cannot validate building-level vulnerability.

### Numerical/software
Deterministic golden tests, property-based invariants, numerical stability, convergence, regression and manifest-based reproducibility.

## Evidence record

Every validation record contains model ID/version and intended use; dataset identity/licence/sample/date range; split and leakage controls; metrics, intervals, baseline and thresholds; geography, asset classes and intensity range; exclusions/failure modes; reviewer/date; and decision.

## Promotion states

- Experimental: no adequate validation evidence.
- Documented: source/equation and applicability described, empirical validity not established.
- Conditionally validated: evidence supports a restricted domain.
- Validated: predeclared criteria met for intended use/domain.
- Retired: unsuitable, superseded or invalidated.

No promotion based solely on plausible-looking output, demo appearance, or passing unit tests.

## Carried-forward evidence limitation

Legacy district-scale exploratory comparisons related to Pakistan's 2022 floods are not asset-level validation. They cannot establish building vulnerability curves, damage ratios, annual loss or portfolio exceedance curves. They may inform data-gap documentation only.
