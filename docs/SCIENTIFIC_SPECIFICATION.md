# CRPA Next — Scientific Specification

**Status:** Design baseline, v0.1.0.  
**Purpose:** Multi-hazard geospatial risk assessment for buildings and infrastructure.

## 1. Intended use

CRPA Next supports transparent screening, scenario analysis, and—only after explicit validation gates—probabilistic loss analysis. It is not automatically an insurance pricing engine, statutory classification, engineering design code, or guarantee of future loss. Every result must state scope, evidence tier, assumptions, uncertainty, and limitations.

## 2. Risk chain

Risk is represented as hazard → exposure → vulnerability → consequence → risk.

For discrete event classes:

    EAL = sum_i [ lambda_i * E(L_i) ]

where lambda_i is annual occurrence rate and E(L_i) is conditional expected loss. For a defined annual exceedance-probability loss curve L(p):

    EAL = integral from 0 to 1 of L(p) dp

The curve convention, endpoint treatment, event completeness, and tail extrapolation must be declared. The system must not invent an unobserved tail or silently assume a zero-loss endpoint.

## 3. Hazard modules

Each module must declare intensity measures, units, spatial/temporal support, event-frequency representation, source/version, nodata semantics, uncertainty, applicability domain, and validation state.

| Hazard | Candidate intensity measures | Critical interpretation |
|---|---|---|
| Flood | depth, velocity, duration, annual exceedance probability | Return-period maps are scenarios, not event catalogues; datum and defence assumptions matter. |
| Wind | gust, duration, direction, terrain/roughness | Gust-to-damage conversion and building-code region require justification. |
| Heat | temperature, degree-hours, duration | Outdoor temperature alone does not establish indoor or operational impact. |
| Wildfire | burn probability, intensity, ember exposure | Active-fire detections are not annual burn probability or building damage. |
| Landslide | susceptibility, trigger rainfall, runout | Susceptibility is not event probability. |
| Drought | SPI/SPEI, soil moisture, duration, water stress | Indicator and accumulation window must match the exposed system. |
| Seismic | PGA/SA, site condition, spectral measures | Ground motion is not structural damage without an applicable response model. |

Unavailable hazard coverage must be represented as unavailable, never as zero risk.

## 4. Exposure

Required: stable asset ID, valid location/geometry with declared CRS, and broad asset class. Optional: replacement value/currency, structural system, year built, storeys, occupancy, floor area, first-floor elevation and vertical datum, and protective measures.

Missing attributes remain missing. Archetype assumptions are allowed only when explicitly declared by a model registry entry and visibly labelled. Currency conversion requires a dated exchange-rate source. Values in different currencies cannot be aggregated without normalization.

## 5. Vulnerability registry

Every function requires a stable ID/version; hazard and intensity measure/units; asset archetype and geography; equation and coefficients; parameter uncertainty; source; calibration and holdout validation datasets; metrics and acceptance criteria; licensing; exclusions; and effective date.

A published function is documented, not necessarily validated. Experimental or out-of-domain functions may support labelled exploratory scenarios only. Damage ratios and damage-state probabilities must not be conflated.

## 6. Portfolio dependence and uncertainty

Event-level losses must be retained before aggregation. Independence between hazards, assets, or events must never be assumed silently. Common-event spatial correlation, cascading hazards, currency, valuation date, and portfolio accumulation must be addressed.

Monte Carlo simulation is not evidence of model validity. Record distributions, dependence assumptions, seed, event set, convergence diagnostics, and uncertainty decomposition. Distinguish hazard, spatial, exposure, vulnerability, frequency/dependence, and consequence uncertainty. Avoid false precision when distributions are unavailable.

## 7. Output claim tiers

| Tier | Permitted output | Minimum evidence |
|---|---|---|
| Screening | hazard indicators, exposure overlap, coverage flags | traceable data and validated geometry/CRS |
| Scenario estimate | conditional damage/loss for a stated scenario | documented intensity and vulnerability assumptions |
| Annualized loss | EAL/AAL | applicable validated frequency and vulnerability models; tail treatment |
| Exceedance loss | EP curve and return-period portfolio loss | validated event set, dependence, aggregation, uncertainty and tail diagnostics |

The weakest material component limits the defensible claim. Scenario loss is not annual probability or annualized loss.

## 8. Non-negotiable scientific invariants

1. Missing data is not zero risk.
2. No extrapolation without a declared method and uncertainty.
3. No validated label without a traceable validation record.
4. No AAL/PML/EP curve from a single return-period map alone.
5. No active-fire-to-annual-probability conversion without a documented statistical method.
6. No silent currency or vertical-datum mixing.
7. No silent vulnerability defaults.
8. Every reported number must be reproducible from a run manifest.
9. Software tests establish software behaviour, not empirical validity.
10. Out-of-domain results are unavailable or exploratory, not silently accepted.

## 9. Release gate

A module requires a scientific specification, data contract, implementation and reference tests, validation report, limitations, and provenance. A module may ship screening-only while probabilistic capabilities remain disabled.
