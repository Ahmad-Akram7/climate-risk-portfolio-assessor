# CRPA Next — Scientific Specification

**Status:** design baseline, version 0.1.0  
**Purpose:** define permitted calculations, required evidence and conditions under which a result must be withheld.

## 1. Intended use

CRPA is a geospatial decision-support system for screening and progressively quantifying physical climate and natural-hazard risk to infrastructure and asset portfolios. It is not an insurer, catastrophe-modelling certification, engineering design code or substitute for site investigation.

Every result states its assessment tier, geographic scope, time horizon, currency, hazard coverage, data coverage, model applicability and unresolved limitations.

## 2. Assessment tiers

| Tier | Permitted output | Minimum evidence |
|---|---|---|
| DEMO | Synthetic examples labelled synthetic | Fixed documented fixtures |
| SCREENING | Hazard indicator and transparent screening score | Traceable source data, spatial QA and declared proxy assumptions |
| ENHANCED | Event/scenario loss estimate | Applicable intensity data, documented vulnerability function and exposure attributes |
| PROBABILISTIC | AAL and exceedance-probability loss metrics | Event frequencies, complete loss curve or event set, dependence treatment, calibrated vulnerability, uncertainty and validation evidence |

A tier is assigned per hazard and output, not globally to a portfolio. Missing prerequisites lower the tier or suppress the output.

## 3. Exposure model

Each asset has a stable ID, WGS84 point or explicitly modelled geometry, and asset class. Optional fields include replacement value and currency, occupancy, construction material, structural system, year built, storey count, floor elevation and usage.

No model silently imputes missing construction attributes, replacement values, floor elevations or coordinates. Each model declares required and optional attributes. Applicability is assessed asset by asset and reported as counts and, where values exist, value-weighted coverage.

Duplicate IDs, invalid geometries, unsupported currencies, invalid units and out-of-domain attributes are blocking errors or explicit quarantine conditions.

## 4. Hazard modules

Each module defines its intensity measure, spatial and temporal support, units, probability semantics, source provenance, nodata semantics, uncertainty and valid asset/model domain.

- **River/pluvial/coastal flood:** depth, velocity, duration, frequency or return-period semantics, flood source, and floor-elevation datum where available.
- **Wind:** gust or sustained speed, averaging period, direction, terrain/exposure and event frequency.
- **Extreme heat:** temperature metric, duration/degree-hours, indoor/outdoor interpretation and relevant asset response.
- **Wildfire:** burn probability, intensity, flame/ember exposure and vegetation/fuel context. Active-fire detections are not annual burn probability.
- **Landslide:** susceptibility, trigger rainfall, slope/geology, runout and temporal probability where available.
- **Drought:** SPI/SPEI or another explicitly defined drought metric, soil moisture, duration and water-stress linkage.
- **Seismic:** ground-motion intensity measure, site conditions and structural response. Seismic is a natural-hazard extension, not automatically a climate hazard.

A layer's absence, blank cell, nodata value or outside-coverage location is never interpreted as zero hazard.

## 5. Vulnerability and consequence

A vulnerability function is versioned and includes: unique ID; hazard and intensity measure; asset archetype; geographic and construction applicability; equation or executable implementation; parameter values and sources; calibration dataset; validation results; uncertainty; units; licence; and known limitations.

Lifecycle states:
- **experimental:** plausible structure, not empirically validated for the declared domain;
- **screening:** defensible proxy for triage, not calibrated loss prediction;
- **calibrated:** parameter estimation supported by relevant observations;
- **validated:** independent performance evaluation meets predeclared acceptance criteria.

A function cannot be promoted based only on code review, a literature citation or a successful software test. No loss output is labelled validated without a documented validation dataset and results.

## 6. Risk calculations

For a loss-exceedance curve expressed as annual exceedance probability p and loss L(p):

    EAL = integral from p=0 to p=1 of L(p) dp

Numerical integration discloses interpolation, endpoint treatment and tail handling. If the supplied curve does not span the integration domain, the system does not silently extrapolate. A truncated integral may be reported only as a clearly labelled partial integral, not complete EAL.

For an event set with annual occurrence rates lambda_i:

    EAL = sum over i of lambda_i * expected event loss_i

Event-rate semantics, event dependence, event sampling and loss uncertainty are recorded. Portfolio aggregation accounts for common events and spatial dependence. Hazard independence is not a default scientific fact and is never silently assumed.

PML always identifies its probability/time convention and the curve or event set from which it was derived. It is not a universal fixed percentile.

## 7. Uncertainty and dependence

Distinguish at minimum:
- measurement and input uncertainty;
- hazard-model uncertainty;
- exposure attribute uncertainty;
- vulnerability parameter/model uncertainty;
- event-frequency uncertainty;
- dependence and aggregation uncertainty.

Report intervals or distributions only when generated by a documented method. A subjective confidence label is not a statistical confidence interval. Unknown uncertainty is marked unknown, not zero.

## 8. Validation

Validation is layered:
1. schema, units, coordinate reference system and geometry;
2. dataset integrity, freshness, coverage and nodata;
3. hazard intensity and probability performance against independent observations;
4. vulnerability/damage-state performance against observed damage;
5. loss calibration and out-of-sample performance;
6. portfolio aggregation, numerical stability and reproducibility.

Metrics, sample size, spatial/temporal split, benchmark, acceptance thresholds and failure cases are recorded before promotion. Pakistan 2022 district aggregates may support contextual comparison but do not constitute building-level vulnerability validation.

## 9. First vertical slice

The first product slice is a flood-screening workflow: import asset CSV; validate coordinates and attributes; inspect spatial coverage; sample a documented flood raster; report valid/nodata/outside-coverage counts; apply only an explicitly registered function; show per-asset calculation trace; export results and provenance. Probabilistic loss is withheld until compatible frequency and validated vulnerability evidence are available.

## 10. Non-negotiable output rules

- Never equate no data with no risk.
- Never call a return-period raster an annual probability without verifying its semantics.
- Never convert active-fire detections into annual burn probability without a model.
- Never use a national or district aggregate as asset-level validation.
- Never report AAL from an incomplete curve as complete AAL.
- Never merge hazard losses under independence without an explicit dependency assumption.
- Never present demo or screening outputs as insurance-grade or regulatory-grade.


## 11. Real-source and historical-evidence policy

CRPA's default source strategy is free-first and global-capable, with Pakistan prioritised for local data enrichment. The candidate source registry is maintained in `docs/DATA_SOURCE_REGISTRY.md`; the statistical method and gating rules are in `docs/PROBABILITY_AND_LOSS_METHODS.md`.

The engine distinguishes:
- provider-supplied scenario probabilities / return periods;
- empirical event rates from completeness-assessed event catalogues;
- modelled extreme-value probabilities from historical time series;
- hazard intensity observations;
- conditional damage functions;
- financial loss.

No raw event count, satellite detection, forecast or scenario raster is automatically a probability. No probability is automatically a damage ratio. Each transformation must be an explicit, versioned method with tests, uncertainty and source provenance.

The first vulnerability source to evaluate for flood screening is the public World Bank/JRC Global Flood Depth-Damage Functions database. It is not automatically calibrated for an individual asset or local building class. GEM/OpenQuake vulnerability functions are restricted to compatible seismic models and taxonomies. No generic loss curve may be applied across hazards.
