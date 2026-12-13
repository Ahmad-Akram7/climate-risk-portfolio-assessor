# CRPA Next — Historical Probability and Loss Estimation Methods

**Status:** methodological requirements; implementation and scientific validation remain pending.

## 1. Separate three different questions

1. **Hazard probability:** how often does a defined physical intensity occur at a location?
2. **Conditional damage:** given that intensity and an asset's characteristics, what damage fraction or loss distribution is expected?
3. **Annualised risk:** combining event frequency and conditional loss, what is the expected annual loss and its uncertainty?

A dataset answering one question must not be silently used as if it answered all three.

## 2. Probability methods by evidence type

### 2.0 Empirical annual occurrence from complete historical years

For a defined event threshold, first reduce the deduplicated and declustered event catalogue to one binary record per valid observation year: at least one qualifying event or none. If k of n complete years contain an event:

    p_hat = k / n

CRPA's initial estimator reports a 95% Wilson score interval for this annual Bernoulli occurrence probability. For a horizon of H years, the stationary independent-year transformation is:

    P(at least one event in H years) = 1 - (1 - p_hat)^H

The interval endpoints are transformed by the same monotonic expression. This method requires an explicit completeness assessment, a stable event definition, valid-year denominator and deduplicated/declustered events. It estimates occurrence of one or more events per year; it does not estimate the number of events within a year or event intensity. Independence and stationarity are assumptions, not facts. If trends, clustering or regime changes are material, suppress the multi-year extrapolation or use a separately validated nonstationary model.

The empirical reciprocal 1/p_hat may be shown as an empirical return period only when p_hat is nonzero, and must not be confused with a fitted extreme-value return level.


### 2.1 Published return-period / annual-exceedance maps

When a provider supplies a return period T under a defined annual-exceedance convention, CRPA may use AEP = 1/T only after verifying the product documentation, event definition, time basis and stationarity assumptions. Preserve the provider's original convention. Do not infer a return period from a map legend that merely labels scenario magnitude.

For JRC GloFAS flood-depth layers, retain each return-period band as a scenario and record the product's own probability semantics. Do not treat the seven depth layers as seven observed events.

### 2.2 Historical event counts

For a complete event catalogue over a valid observation period T years, a first-order stationary Poisson estimate is:

    lambda_hat = N / T
    P(at least one event in t years) = 1 - exp(-lambda_hat * t)

This is only permitted when:
- event definition, threshold and geographic footprint are explicit;
- observation completeness and catalogue start date are assessed;
- duplicate reports and multi-record storms are declustered into physical events;
- event clustering/overdispersion and nonstationarity are tested;
- uncertainty on lambda and the resulting probability is reported.

Do not apply this formula to raw FIRMS detections, unfiltered news reports, incomplete disaster databases or multiple track points from the same cyclone.

### 2.3 Gridded historical time series

For ERA5/ERA5-Land or another time series:
- define the exact variable, units, height, averaging interval and quality controls;
- derive annual maxima or threshold exceedance series using a documented rule;
- check missing hours/days and changes in product version;
- evaluate stationarity and serial dependence;
- fit candidate extreme-value distributions only with goodness-of-fit diagnostics and uncertainty;
- compare GEV annual-maxima and/or POT-GPD methods where justified;
- validate estimates against independent station observations where available.

A 10 m reanalysis gust is not a site-specific roof-level design gust. Exposure, terrain, height conversion and local bias require separate treatment.

### 2.4 Burned-area observations

For MCD64A1, derive a pixel-year burn indicator only where the QA layers indicate a valid observation period. Estimate empirical annual burn frequency using valid observed years as the denominator. Report the valid-year count and interval uncertainty. This is a historical empirical frequency, not automatically a future annual burn probability. Account for spatial resolution, small-fire omission, land-cover change and temporal dependence.

FIRMS active-fire detections are useful for event monitoring and cross-checking; they are not themselves a burned-area probability series.

### 2.5 Flood history

Use complementary evidence:
- published depth/return-period maps for hazard scenarios;
- GFM and other satellite observations for observed flood extent and event timing;
- GPM/ERA5 precipitation for meteorological triggers;
- GloFAS discharge products where relevant;
- official local event inventories and gauge data where available.

A rainfall event, river discharge event, mapped inundation and recorded disaster loss are different observations. Event linkage must be spatially and temporally justified. Satellite observation gaps and cloud limitations must be represented.

## 3. Vulnerability and damage functions

A loss estimate requires a compatible vulnerability relationship. Every function must declare:
- hazard intensity measure and units;
- asset archetype / occupancy / construction taxonomy;
- region and building-code applicability;
- damage metric (fractional damage, repair cost, downtime, etc.);
- source, calibration sample, parameter uncertainty and licence;
- independent validation domain and performance;
- extrapolation limits and missing-attribute behaviour.

Initial allowed use:
- World Bank/JRC global flood depth-damage functions: screening-level fractional damage for matching asset classes and stated geographic scope. Use documented country maximum-damage values and curve categories; do not claim local validation.
- GEM/OpenQuake functions: seismic-only and only for matching intensity measure and taxonomy.

No generic experimental curve is permitted to produce an unqualified financial loss. Wind, wildfire and heat loss must be withheld until compatible evidence is registered. A hazard exposure indicator may still be shown separately.

## 4. Annualised expected loss

For a complete loss exceedance curve L(p), where p is annual exceedance probability:

    EAL = integral_0^1 L(p) dp

The calculation must document interpolation, endpoints, tail treatment and currency basis. If the curve is incomplete, report a clearly labelled partial integral or suppress EAL; never silently extrapolate the tail.

For a discrete event set with annual rates lambda_i and conditional event loss E[L_i]:

    EAL = sum_i lambda_i * E[L_i]

If events are simulated, preserve event-set generation, weights, random seeds and uncertainty. Avoid double-counting event footprints and account for event dependence.

## 5. Uncertainty reporting

Where data support it, propagate:
- event-frequency uncertainty;
- hazard intensity / measurement uncertainty;
- model parameter uncertainty;
- asset attribute and replacement-value uncertainty;
- vulnerability model uncertainty;
- spatial and cross-hazard dependence.

Use bootstrap, likelihood intervals, posterior distributions or Monte Carlo only when the chosen method's assumptions are stated and tested. Distinguish confidence intervals, credible intervals, prediction intervals and scenario ranges. Never fabricate a confidence percentage.

## 6. Output gating

| Evidence available | Allowed output |
|---|---|
| Hazard layer only | Intensity / scenario exposure, coverage and provenance |
| Historical catalogue with completeness assessment | Empirical event frequency and interval, if method assumptions pass |
| Long historical time series with extreme-value diagnostics | Modelled return levels/AEP with uncertainty and validation caveats |
| Compatible screening damage curve | Screening loss range, visibly labelled and taxonomy-limited |
| Calibrated vulnerability + adequate hazard frequency/event set | Probabilistic loss metrics with uncertainty |
| Missing replacement value or asset taxonomy | Physical intensity/exposure only; no invented financial loss |

## 7. Acceptance tests

- Known analytic Poisson cases reproduce expected event probabilities.
- Event declustering prevents cyclone track points becoming separate storms.
- Missing years and invalid raster QA do not enter denominators as non-events.
- GEV/POT estimators expose diagnostics and reject insufficient samples.
- Return-period conversion is tested against documented conventions.
- EAL tests cover complete curves, partial curves, tail policies and currency consistency.
- Loss outputs are blocked for incompatible vulnerability taxonomy or missing required asset fields.
- Repeated runs with fixed inputs and seed are reproducible.


## 8. NASA POWER daily series

NASA POWER provides a free public daily point API with UTC time series extending from 1981 to near real time. CRPA may use its temperature, precipitation, 10 m wind-speed and humidity parameters for historical climate context and annual-extreme extraction.

The API's meteorological grid is coarse relative to individual buildings (the provider documents a global 0.5-degree grid for the daily service, while parameter source resolution can differ). It is not an on-site weather station and must not be presented as asset-scale design wind or local flood depth. Record parameter, units, source product, API version, date range, coordinate and fill-value semantics. Cache requests by provider grid cell and period rather than repeating identical requests for nearby assets.

The first adapter preserves provider fill values as missing observations. It does not convert missing values to zero, fit extreme-value distributions, or produce loss estimates.
