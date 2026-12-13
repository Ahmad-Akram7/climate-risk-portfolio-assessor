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
