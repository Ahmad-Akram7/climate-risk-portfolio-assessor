# CRPA Next — Free-First Real Data Source Registry

**Registry status:** candidate sources researched 2026-12-13.  
**Important:** a source being listed does not mean its API has been integrated, a dataset has been downloaded, or the data has passed CRPA quality checks. Each connector must verify current terms, coverage, version and response schema at runtime.

## Selection rules

1. Prefer official scientific agencies and open research repositories.
2. No paid API or mandatory paid tier may be required for core assessment.
3. Free registration, access tokens and manual acceptance of dataset terms are permitted; credentials stay outside Git and logs.
4. Prefer bulk gridded products for reproducible historical analysis and APIs for discovery, metadata, monitoring and bounded queries.
5. Record dataset version, retrieval time, checksum, licence, variables, units, CRS, time coverage, resolution, quality flags and processing lineage.
6. Do not treat a forecast, detection, susceptibility map or climate indicator as an annual probability unless the provider defines that probability or CRPA estimates it with a validated method.

## Candidate source matrix

| Hazard / role | Primary source | Access and cost | Appropriate use | Critical limitation |
|---|---|---|---|---|
| River flood intensity | JRC / Copernicus Global Flood Hazard Maps v2.1 | Public dataset; available through the Google Earth Engine catalogue and other CEMS distribution routes | Global riverine flood-depth scenarios at RP10, 20, 50, 75, 100, 200 and 500 | Riverine only; scenario maps are not observed event histories; confirm exact AEP semantics, grid, permanent-water and spurious-depth masks |
| Flood monitoring / events | Copernicus Global Flood Monitoring (GFM) | Free CEMS service; REST APIs and OGC WMS documented | Satellite-observed flood extent and event monitoring | Observation record and cloud/sensor limitations; not a complete historical flood inventory or depth-damage model |
| Flood forecasting / hydrology | Copernicus GloFAS | Free data access through Copernicus Early Warning Data Store; account/terms may apply | River discharge forecasts and reanalysis/reforecast products where available | Discharge is not inundation depth; requires hydrologic/hydraulic interpretation and model-version metadata |
| Flood damage relationship | World Bank / JRC Global Flood Depth-Damage Functions | Public dataset under Open Database License; XLSX database and methodology report | Broad screening-level fractional damage curves and maximum damage values, with geography/occupancy distinctions | Literature-derived global curves are not locally calibrated for every building; do not call them validated for an individual asset |
| Historical precipitation / flood trigger | NASA GPM IMERG | Public NASA product distribution; some download routes require Earthdata/PPS registration | Precipitation history, storm accumulation and trigger analysis | Satellite precipitation is not flood extent or flood probability; record product run, latency, scale and uncertainty |
| Wind / heat / rainfall climatology | Copernicus ERA5 / ERA5-Land | Free CDS access; account and acceptance of dataset terms required; API access | Hourly historical meteorological variables, including 10 m wind components, gust, 2 m temperature and precipitation | Reanalysis is gridded model-assimilated data, not an on-site anemometer or building-level measurement; account for resolution, bias and extremes |
| Daily wind / heat / rainfall history | NASA POWER Daily Point API | Free public API; no API key; UTC daily point time series from 1981 to near real time; parameter-specific source resolution | Historical daily temperature, precipitation, 10 m wind speed and humidity at a point | Coarse grid and parameter-specific source resolution; not a local station or asset-scale design extreme; cache by grid cell and retain fill values |
| Tropical cyclone wind events | NOAA NCEI IBTrACS | Public downloadable CSV, NetCDF and shapefile products | Historical global tropical-cyclone tracks and intensity attributes | Best-track wind is not a local building gust; basin/agency differences and historical observing-system changes matter |
| Active wildfire observations | NASA FIRMS | Free MAP_KEY registration required for API/map services | Active-fire detections and near-real-time monitoring | Detection points are not burned area, annual burn probability, fire intensity at an asset or damage |
| Historical burned area | NASA MODIS MCD64A1 Collection 6.1 | Public NASA LP DAAC product; global monthly 500 m burned-area and QA layers | Annual burned-area history and per-pixel observation-validity tracking | Burned-area omission/commission, small fires and valid-observation periods matter; never count missing/invalid pixels as unburned |
| Seismic event catalogue (optional extension) | USGS ComCat FDSN Event API | Public API; GeoJSON query support | Historical earthquake event catalogue and event metadata | Earthquake catalogue completeness varies by magnitude, region and time; event magnitude alone is not site ground motion |
| Seismic vulnerability (optional extension) | GEM OpenQuake Vulnerability Models | Open-access model repository and documentation | Seismic fragility/vulnerability functions for matching taxonomies | Applies only to stated seismic intensity measures and building taxonomy; never repurpose as wind/flood/fire vulnerability |
| Terrain / exposure covariates | Copernicus DEM, ESA WorldCover, GHSL | Public download/catalogue routes; verify each product licence | Terrain, land cover and built-up/exposure context | Resolution, date, classification uncertainty and vertical datum must be retained |

## Initial integration order

### Stage A — no-secret public connectors
1. NASA POWER daily point API for historical temperature, precipitation, wind-speed and humidity series.
2. ERA5 CDS metadata/request adapter. Dataset request execution must support user-supplied credentials and terms acceptance without embedding secrets.
3. NOAA IBTrACS versioned bulk-file manifest and parser.
4. JRC flood map catalogue metadata and GloFAS/GFM service metadata adapters.
5. USGS ComCat remains an optional seismic extension, not a core climate-risk input.

### Stage B — key/account-backed connectors
5. [x] NASA FIRMS area API connector using a user-supplied MAP_KEY. Supports bounded WGS84 bbox and 1–5 day requests for MODIS/VIIRS standard and near-real-time products; preserves sensor-specific brightness fields and confidence labels.
6. NASA Earthdata/IMERG download adapter where registration is required.
7. NASA MODIS MCD64A1 collection downloader/parser.

### Stage C — domain-specific vulnerability registry
8. Register World Bank/JRC global flood depth-damage data as a **screening** model with explicit taxonomy and geographic applicability.
9. Keep wind, wildfire and heat loss outputs unavailable until a credible, open, hazard-specific and asset-compatible vulnerability source is identified and independently evaluated.
10. Add seismic only as a separate optional hazard family with its own intensity, taxonomy and GEM functions.

## Connector contract

Every source adapter must expose:

- `source_id`, provider, product and version;
- query parameters and geographic/time scope;
- authentication mode: none, free key, or free account/token;
- terms/licence and attribution requirements;
- request timestamp, response status, provider request ID where available;
- raw response checksum and immutable raw-object location;
- parsed schema version, units, CRS, temporal basis and quality flags;
- retries with bounded exponential backoff, rate-limit handling and explicit timeouts;
- typed errors for authentication, rate limit, unavailable, invalid response, schema drift and incomplete download;
- tests with recorded, redistributable fixtures (never live API calls as unit-test dependencies).

API credentials must be supplied through environment variables or a secrets manager, redacted from logs, and never committed to repository files.

## Source references

- JRC Global River Flood Hazard Maps v2.1: https://developers.google.com/earth-engine/datasets/catalog/JRC_CEMS_GLOFAS_FloodHazard_v2_1
- Copernicus CEMS data access: https://emergency.copernicus.eu/data/
- GloFAS data and services: https://global-flood.emergency.copernicus.eu/general-information/data-and-services/
- World Bank Global Flood Depth-Damage Functions: https://datacatalog.worldbank.org/search/dataset/0065170/global-flood-depth-damage-functions
- JRC flood depth-damage methodology: https://publications.jrc.ec.europa.eu/repository/handle/JRC105688
- ERA5 hourly single-level data: https://cds.climate.copernicus.eu/datasets/reanalysis-era5-single-levels
- CDS API access: https://cds.climate.copernicus.eu/how-to-api
- NOAA IBTrACS: https://www.ncei.noaa.gov/products/international-best-track-archive
- NASA FIRMS API: https://firms.modaps.eosdis.nasa.gov/content/academy/data_api/firms_api_use.html
- NASA MCD64A1: https://ladsweb.modaps.eosdis.nasa.gov/missions-and-measurements/products/MCD64A1
- NASA GPM IMERG: https://gpm.nasa.gov/data/imerg
- NASA POWER Daily API: https://power.larc.nasa.gov/docs/services/api/temporal/daily/
- USGS ComCat API (optional seismic extension): https://earthquake.usgs.gov/fdsnws/event/1/
- GEM vulnerability documentation: https://docs.openquake.org/vulnerability/overview.html
