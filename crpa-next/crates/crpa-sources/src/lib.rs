//! External source adapters. Provider retrieval is kept separate from scientific
//! interpretation. Live requests are integration concerns; unit tests use fixtures.

use crpa_domain::GeoPoint;
use reqwest::{Client, StatusCode};
use serde::Deserialize;
use std::{error::Error, fmt, time::Duration};

const USGS_COMCAT_ENDPOINT: &str = "https://earthquake.usgs.gov/fdsnws/event/1/query";

/// Bounded query for the public USGS ComCat FDSN event service.
#[derive(Debug, Clone, PartialEq)]
pub struct ComcatQuery {
    /// Inclusive UTC calendar date, YYYY-MM-DD.
    pub start_date: String,
    /// Inclusive UTC calendar date, YYYY-MM-DD.
    pub end_date: String,
    pub min_magnitude: Option<f64>,
    pub limit: u32,
}

impl ComcatQuery {
    pub fn validate(&self) -> Result<(), SourceError> {
        if !valid_date(&self.start_date) || !valid_date(&self.end_date) {
            return Err(SourceError::InvalidQuery(
                "dates must use YYYY-MM-DD".into(),
            ));
        }
        if self.start_date > self.end_date {
            return Err(SourceError::InvalidQuery(
                "start_date must not follow end_date".into(),
            ));
        }
        if let Some(magnitude) = self.min_magnitude {
            if !magnitude.is_finite() || !(-2.0..=10.0).contains(&magnitude) {
                return Err(SourceError::InvalidQuery(
                    "min_magnitude must be finite and between -2 and 10".into(),
                ));
            }
        }
        if self.limit == 0 || self.limit > 20_000 {
            return Err(SourceError::InvalidQuery(
                "limit must be between 1 and 20000".into(),
            ));
        }
        Ok(())
    }
}

fn valid_date(value: &str) -> bool {
    let b = value.as_bytes();
    if b.len() != 10
        || b[4] != b'-'
        || b[7] != b'-'
        || !b
            .iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
    {
        return false;
    }
    let month = value[5..7].parse::<u8>().ok();
    let day = value[8..10].parse::<u8>().ok();
    match (month, day) {
        (Some(1 | 3 | 5 | 7 | 8 | 10 | 12), Some(1..=31)) => true,
        (Some(4 | 6 | 9 | 11), Some(1..=30)) => true,
        (Some(2), Some(1..=29)) => true,
        _ => false,
    }
}

/// One earthquake event as returned by ComCat. Coordinates are WGS84 and depth is km.
#[derive(Debug, Clone, PartialEq)]
pub struct ComcatEvent {
    pub event_id: String,
    pub magnitude: Option<f64>,
    pub place: Option<String>,
    pub time_epoch_ms: i64,
    pub updated_epoch_ms: Option<i64>,
    pub significance: Option<u64>,
    pub event_type: Option<String>,
    pub location: Option<GeoPoint>,
    pub depth_km: Option<f64>,
    pub event_url: Option<String>,
}

/// Retrieval metadata kept with the parsed catalogue.
#[derive(Debug, Clone, PartialEq)]
pub struct ComcatBatch {
    pub provider: &'static str,
    pub query: ComcatQuery,
    pub retrieved_at_unix_ms: u128,
    pub provider_generated_epoch_ms: Option<i64>,
    pub events: Vec<ComcatEvent>,
}

/// Small public API client. The endpoint is fixed to prevent arbitrary URL fetching.
#[derive(Clone)]
pub struct ComcatClient {
    client: Client,
}

impl ComcatClient {
    pub fn new() -> Result<Self, SourceError> {
        let client = Client::builder()
            .user_agent(concat!(
                "CRPA-Next/",
                env!("CARGO_PKG_VERSION"),
                " (public-data-client)"
            ))
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(60))
            .build()
            .map_err(|e| SourceError::Transport(e.to_string()))?;
        Ok(Self { client })
    }

    pub async fn fetch_events(&self, query: ComcatQuery) -> Result<ComcatBatch, SourceError> {
        query.validate()?;
        let limit = query.limit.to_string();
        let mut request = self.client.get(USGS_COMCAT_ENDPOINT).query(&[
            ("format", "geojson"),
            ("starttime", query.start_date.as_str()),
            ("endtime", query.end_date.as_str()),
            ("orderby", "time-asc"),
            ("limit", limit.as_str()),
        ]);
        if let Some(magnitude) = query.min_magnitude {
            request = request.query(&[("minmagnitude", magnitude.to_string())]);
        }

        let response = request
            .send()
            .await
            .map_err(|e| SourceError::Transport(e.to_string()))?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(SourceError::HttpStatus {
                status,
                body_excerpt: body.chars().take(512).collect(),
            });
        }
        let payload: ComcatFeatureCollection = response
            .json()
            .await
            .map_err(|e| SourceError::InvalidResponse(e.to_string()))?;
        let mut events = Vec::with_capacity(payload.features.len());
        for feature in payload.features {
            let coordinates = feature.geometry.map(|geometry| geometry.coordinates);
            let location = match coordinates.as_deref() {
                Some(values) if values.len() >= 2 => {
                    Some(GeoPoint::new(values[0], values[1]).map_err(|e| {
                        SourceError::InvalidResponse(format!(
                            "event {} has invalid coordinates: {e}",
                            feature.id
                        ))
                    })?)
                }
                _ => None,
            };
            events.push(ComcatEvent {
                event_id: feature.id,
                magnitude: feature.properties.mag,
                place: feature.properties.place,
                time_epoch_ms: feature.properties.time,
                updated_epoch_ms: feature.properties.updated,
                significance: feature.properties.sig,
                event_type: feature.properties.event_type,
                location,
                depth_km: coordinates
                    .as_deref()
                    .and_then(|values| values.get(2).copied()),
                event_url: feature.properties.url,
            });
        }
        Ok(ComcatBatch {
            provider: "USGS ComCat",
            query,
            retrieved_at_unix_ms: now_unix_ms(),
            provider_generated_epoch_ms: payload.metadata.map(|m| m.generated),
            events,
        })
    }
}

fn now_unix_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

#[derive(Debug, Deserialize)]
struct ComcatFeatureCollection {
    #[serde(default)]
    metadata: Option<ComcatMetadata>,
    #[serde(default)]
    features: Vec<ComcatFeature>,
}

#[derive(Debug, Deserialize)]
struct ComcatMetadata {
    generated: i64,
}

#[derive(Debug, Deserialize)]
struct ComcatFeature {
    id: String,
    properties: ComcatProperties,
    geometry: Option<ComcatGeometry>,
}

#[derive(Debug, Deserialize)]
struct ComcatProperties {
    mag: Option<f64>,
    place: Option<String>,
    time: i64,
    updated: Option<i64>,
    sig: Option<u64>,
    #[serde(rename = "type")]
    event_type: Option<String>,
    url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ComcatGeometry {
    coordinates: Vec<f64>,
}

#[derive(Debug)]
pub enum SourceError {
    InvalidQuery(String),
    Transport(String),
    HttpStatus {
        status: StatusCode,
        body_excerpt: String,
    },
    InvalidResponse(String),
}

impl fmt::Display for SourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidQuery(message) => write!(f, "invalid ComCat query: {message}"),
            Self::Transport(message) => write!(f, "source transport error: {message}"),
            Self::HttpStatus {
                status,
                body_excerpt,
            } => write!(f, "source returned HTTP {status}: {body_excerpt}"),
            Self::InvalidResponse(message) => write!(f, "invalid source response: {message}"),
        }
    }
}
impl Error for SourceError {}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = r#"{
      "type":"FeatureCollection",
      "metadata":{"generated":1735689600000,"count":1},
      "features":[{
        "type":"Feature","id":"us7000abcd",
        "properties":{"mag":5.2,"place":"10 km NE of Test","time":1735600000000,"updated":1735600100000,"sig":417,"type":"earthquake","url":"https://earthquake.usgs.gov/earthquakes/eventpage/us7000abcd"},
        "geometry":{"type":"Point","coordinates":[73.1,33.2,12.5]}
      }]
    }"#;

    #[test]
    fn validates_bounded_query() {
        let valid = ComcatQuery {
            start_date: "2020-01-01".into(),
            end_date: "2020-12-31".into(),
            min_magnitude: Some(4.5),
            limit: 1000,
        };
        assert!(valid.validate().is_ok());
        let mut invalid = valid.clone();
        invalid.limit = 0;
        assert!(invalid.validate().is_err());
        let mut invalid = valid.clone();
        invalid.start_date = "2021-01-01".into();
        assert!(invalid.validate().is_err());
    }

    #[test]
    fn parses_recorded_comcat_geojson_fixture() {
        let payload: ComcatFeatureCollection = serde_json::from_str(FIXTURE).unwrap();
        let feature = payload.features.into_iter().next().unwrap();
        let point = GeoPoint::new(
            feature.geometry.as_ref().unwrap().coordinates[0],
            feature.geometry.as_ref().unwrap().coordinates[1],
        )
        .unwrap();
        assert_eq!(feature.id, "us7000abcd");
        assert_eq!(feature.properties.mag, Some(5.2));
        assert_eq!(point.longitude(), 73.1);
        assert_eq!(point.latitude(), 33.2);
        assert_eq!(feature.geometry.unwrap().coordinates[2], 12.5);
    }

    #[test]
    fn rejects_invalid_date_shape() {
        let query = ComcatQuery {
            start_date: "01-01-2020".into(),
            end_date: "2020-12-31".into(),
            min_magnitude: None,
            limit: 100,
        };
        assert!(query.validate().is_err());
    }
}


/// NASA POWER daily meteorological parameters supported by the first adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PowerParameter {
    Temperature2m,
    Temperature2mMax,
    Temperature2mMin,
    PrecipitationCorrected,
    WindSpeed10m,
    RelativeHumidity2m,
}

impl PowerParameter {
    fn api_name(self) -> &'static str {
        match self {
            Self::Temperature2m => "T2M",
            Self::Temperature2mMax => "T2M_MAX",
            Self::Temperature2mMin => "T2M_MIN",
            Self::PrecipitationCorrected => "PRECTOTCORR",
            Self::WindSpeed10m => "WS10M",
            Self::RelativeHumidity2m => "RH2M",
        }
    }
}

/// Daily point query for NASA POWER. Dates are UTC calendar dates in YYYYMMDD form.
#[derive(Debug, Clone, PartialEq)]
pub struct PowerDailyQuery {
    pub location: GeoPoint,
    pub start_date: String,
    pub end_date: String,
    pub parameters: Vec<PowerParameter>,
}

impl PowerDailyQuery {
    pub fn validate(&self) -> Result<(), SourceError> {
        if !valid_power_date(&self.start_date) || !valid_power_date(&self.end_date) {
            return Err(SourceError::InvalidQuery(
                "NASA POWER dates must use YYYYMMDD".into(),
            ));
        }
        if self.start_date > self.end_date {
            return Err(SourceError::InvalidQuery(
                "NASA POWER start_date must not follow end_date".into(),
            ));
        }
        if self.parameters.is_empty() || self.parameters.len() > 20 {
            return Err(SourceError::InvalidQuery(
                "NASA POWER requires between 1 and 20 parameters".into(),
            ));
        }
        let mut seen = std::collections::HashSet::new();
        if self.parameters.iter().any(|p| !seen.insert(p.api_name())) {
            return Err(SourceError::InvalidQuery(
                "NASA POWER parameter list contains duplicates".into(),
            ));
        }
        Ok(())
    }
}

fn valid_power_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 8 || !bytes.iter().all(u8::is_ascii_digit) {
        return false;
    }
    let month = value[4..6].parse::<u8>().ok();
    let day = value[6..8].parse::<u8>().ok();
    match (month, day) {
        (Some(1 | 3 | 5 | 7 | 8 | 10 | 12), Some(1..=31)) => true,
        (Some(4 | 6 | 9 | 11), Some(1..=30)) => true,
        (Some(2), Some(1..=29)) => true,
        _ => false,
    }
}

/// Parsed NASA POWER daily series. A None value is provider-declared fill/missing data.
#[derive(Debug, Clone, PartialEq)]
pub struct PowerDailyBatch {
    pub provider: &'static str,
    pub query: PowerDailyQuery,
    pub retrieved_at_unix_ms: u128,
    pub api_version: Option<String>,
    pub product_title: Option<String>,
    pub source_products: Vec<String>,
    pub fill_value: Option<f64>,
    /// Parameter -> UTC date (YYYYMMDD) -> value; provider fill values become None.
    pub values: std::collections::BTreeMap<
        String,
        std::collections::BTreeMap<String, Option<f64>>,
    >,
    /// Parameter -> provider-reported unit, when supplied.
    pub units: std::collections::BTreeMap<String, String>,
}

/// Public NASA POWER API client. It requires no API key; cache by grid cell and date range.
#[derive(Clone)]
pub struct PowerClient {
    client: Client,
}

impl PowerClient {
    pub fn new() -> Result<Self, SourceError> {
        let client = Client::builder()
            .user_agent(concat!(
                "CRPA-Next/",
                env!("CARGO_PKG_VERSION"),
                " (NASA-POWER-public-data-client)"
            ))
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(90))
            .build()
            .map_err(|e| SourceError::Transport(e.to_string()))?;
        Ok(Self { client })
    }

    pub async fn fetch_daily(
        &self,
        query: PowerDailyQuery,
    ) -> Result<PowerDailyBatch, SourceError> {
        query.validate()?;
        let parameter_list = query
            .parameters
            .iter()
            .map(|parameter| parameter.api_name())
            .collect::<Vec<_>>()
            .join(",");
        let longitude = query.location.longitude().to_string();
        let latitude = query.location.latitude().to_string();

        let response = self
            .client
            .get("https://power.larc.nasa.gov/api/temporal/daily/point")
            .query(&[
                ("parameters", parameter_list.as_str()),
                ("community", "RE"),
                ("longitude", longitude.as_str()),
                ("latitude", latitude.as_str()),
                ("start", query.start_date.as_str()),
                ("end", query.end_date.as_str()),
                ("format", "JSON"),
                ("time-standard", "UTC"),
            ])
            .send()
            .await
            .map_err(|e| SourceError::Transport(e.to_string()))?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(SourceError::HttpStatus {
                status,
                body_excerpt: body.chars().take(512).collect(),
            });
        }

        let payload: serde_json::Value = response
            .json()
            .await
            .map_err(|e| SourceError::InvalidResponse(e.to_string()))?;
        let header = payload
            .get("header")
            .ok_or_else(|| SourceError::InvalidResponse("missing header".into()))?;
        let properties = payload
            .pointer("/properties/parameter")
            .and_then(serde_json::Value::as_object)
            .ok_or_else(|| {
                SourceError::InvalidResponse("missing properties.parameter object".into())
            })?;

        let fill_value = header.get("fill_value").and_then(serde_json::Value::as_f64);
        let mut values = std::collections::BTreeMap::new();
        for parameter in &query.parameters {
            let name = parameter.api_name();
            let date_values = properties
                .get(name)
                .and_then(serde_json::Value::as_object)
                .ok_or_else(|| {
                    SourceError::InvalidResponse(format!(
                        "NASA POWER response omitted requested parameter {name}"
                    ))
                })?;
            let mut series = std::collections::BTreeMap::new();
            for (date, value) in date_values {
                let numeric = value.as_f64();
                let cleaned = numeric.filter(|v| {
                    v.is_finite() && fill_value != Some(*v) && *v != -999.0
                });
                series.insert(date.clone(), cleaned);
            }
            values.insert(name.to_string(), series);
        }

        let mut units = std::collections::BTreeMap::new();
        if let Some(parameter_metadata) = payload
            .get("parameters")
            .and_then(serde_json::Value::as_object)
        {
            for parameter in &query.parameters {
                let name = parameter.api_name();
                if let Some(unit) = parameter_metadata
                    .get(name)
                    .and_then(|metadata| metadata.get("units"))
                    .and_then(serde_json::Value::as_str)
                {
                    units.insert(name.to_string(), unit.to_string());
                }
            }
        }

        let source_products = header
            .get("sources")
            .and_then(serde_json::Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(serde_json::Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();

        Ok(PowerDailyBatch {
            provider: "NASA POWER",
            query,
            retrieved_at_unix_ms: now_unix_ms(),
            api_version: header
                .get("api_version")
                .and_then(serde_json::Value::as_str)
                .map(str::to_string),
            product_title: header
                .get("title")
                .and_then(serde_json::Value::as_str)
                .map(str::to_string),
            source_products,
            fill_value,
            values,
            units,
        })
    }
}

#[cfg(test)]
mod power_tests {
    use super::*;

    const FIXTURE: &str = r#"{
      "header": {
        "title": "NASA/POWER CERES/MERRA2 Native Resolution Daily Data",
        "api_version": "2.5.8",
        "sources": ["merra2", "power_901"],
        "fill_value": -999.0
      },
      "parameters": {
        "T2M_MAX": {"units": "C", "longname": "Temperature at 2 Meters Maximum"},
        "PRECTOTCORR": {"units": "mm/day", "longname": "Precipitation Corrected"}
      },
      "properties": {
        "parameter": {
          "T2M_MAX": {"20240101": 18.2, "20240102": -999.0},
          "PRECTOTCORR": {"20240101": 2.4, "20240102": 0.0}
        }
      }
    }"#;

    #[test]
    fn validates_power_dates_and_parameters() {
        let location = GeoPoint::new(73.05, 33.75).unwrap();
        let query = PowerDailyQuery {
            location,
            start_date: "20240101".into(),
            end_date: "20240131".into(),
            parameters: vec![
                PowerParameter::Temperature2mMax,
                PowerParameter::PrecipitationCorrected,
            ],
        };
        assert!(query.validate().is_ok());

        let mut invalid = query.clone();
        invalid.end_date = "20241340".into();
        assert!(invalid.validate().is_err());

        let mut duplicate = query;
        duplicate.parameters.push(PowerParameter::Temperature2mMax);
        assert!(duplicate.validate().is_err());
    }

    #[test]
    fn parses_power_values_and_preserves_missingness() {
        let payload: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
        let parameter_map = payload.pointer("/properties/parameter").unwrap();
        let maximum = parameter_map
            .get("T2M_MAX")
            .unwrap()
            .as_object()
            .unwrap();
        assert_eq!(maximum.get("20240101").unwrap().as_f64(), Some(18.2));
        assert_eq!(maximum.get("20240102").unwrap().as_f64(), Some(-999.0));
        assert_eq!(
            payload
                .pointer("/header/fill_value")
                .unwrap()
                .as_f64(),
            Some(-999.0)
        );
    }
}
