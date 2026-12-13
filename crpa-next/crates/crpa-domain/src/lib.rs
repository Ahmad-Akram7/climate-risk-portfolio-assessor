//! Core domain types. These validate structural invariants, not scientific suitability.

use std::fmt;

/// A WGS84 longitude/latitude point in decimal degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeoPoint {
    longitude: f64,
    latitude: f64,
}

impl GeoPoint {
    pub fn new(longitude: f64, latitude: f64) -> Result<Self, DomainError> {
        if !longitude.is_finite() || !latitude.is_finite() {
            return Err(DomainError::NonFiniteCoordinate);
        }
        if !(-180.0..=180.0).contains(&longitude) {
            return Err(DomainError::LongitudeOutOfRange(longitude));
        }
        if !(-90.0..=90.0).contains(&latitude) {
            return Err(DomainError::LatitudeOutOfRange(latitude));
        }
        Ok(Self {
            longitude,
            latitude,
        })
    }
    pub fn longitude(self) -> f64 {
        self.longitude
    }
    pub fn latitude(self) -> f64 {
        self.latitude
    }
}

/// Positive replacement value with an explicit three-letter currency code.
#[derive(Debug, Clone, PartialEq)]
pub struct ReplacementValue {
    amount: f64,
    currency: String,
}

impl ReplacementValue {
    pub fn new(amount: f64, currency: impl Into<String>) -> Result<Self, DomainError> {
        let currency = currency.into();
        if !amount.is_finite() || amount <= 0.0 {
            return Err(DomainError::InvalidReplacementValue);
        }
        if currency.len() != 3 || !currency.bytes().all(|b| b.is_ascii_uppercase()) {
            return Err(DomainError::InvalidCurrencyCode(currency));
        }
        Ok(Self { amount, currency })
    }
    pub fn amount(&self) -> f64 {
        self.amount
    }
    pub fn currency(&self) -> &str {
        &self.currency
    }
}

/// Minimal physical asset. Unknown attributes remain None; no defaults are inferred.
#[derive(Debug, Clone, PartialEq)]
pub struct Asset {
    id: String,
    location: GeoPoint,
    asset_class: String,
    replacement_value: Option<ReplacementValue>,
    construction_material: Option<String>,
    structural_system: Option<String>,
    year_built: Option<u16>,
    storeys: Option<u16>,
    first_floor_elevation_m: Option<f64>,
}

impl Asset {
    pub fn new(
        id: impl Into<String>,
        location: GeoPoint,
        asset_class: impl Into<String>,
    ) -> Result<Self, DomainError> {
        let id = id.into();
        let asset_class = asset_class.into();
        if id.trim().is_empty() {
            return Err(DomainError::EmptyAssetId);
        }
        if asset_class.trim().is_empty() {
            return Err(DomainError::EmptyAssetClass);
        }
        Ok(Self {
            id,
            location,
            asset_class,
            replacement_value: None,
            construction_material: None,
            structural_system: None,
            year_built: None,
            storeys: None,
            first_floor_elevation_m: None,
        })
    }
    pub fn with_replacement_value(mut self, value: ReplacementValue) -> Self {
        self.replacement_value = Some(value);
        self
    }
    pub fn with_construction_material(mut self, value: impl Into<String>) -> Self {
        self.construction_material = Some(value.into());
        self
    }
    pub fn with_structural_system(mut self, value: impl Into<String>) -> Self {
        self.structural_system = Some(value.into());
        self
    }
    pub fn with_year_built(mut self, year: u16) -> Self {
        self.year_built = Some(year);
        self
    }
    pub fn with_storeys(mut self, storeys: u16) -> Result<Self, DomainError> {
        if storeys == 0 {
            return Err(DomainError::InvalidStoreyCount);
        }
        self.storeys = Some(storeys);
        Ok(self)
    }
    pub fn with_first_floor_elevation_m(mut self, elevation: f64) -> Result<Self, DomainError> {
        if !elevation.is_finite() {
            return Err(DomainError::NonFiniteElevation);
        }
        self.first_floor_elevation_m = Some(elevation);
        Ok(self)
    }
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn location(&self) -> GeoPoint {
        self.location
    }
    pub fn asset_class(&self) -> &str {
        &self.asset_class
    }
    pub fn replacement_value(&self) -> Option<&ReplacementValue> {
        self.replacement_value.as_ref()
    }
    pub fn construction_material(&self) -> Option<&str> {
        self.construction_material.as_deref()
    }
    pub fn structural_system(&self) -> Option<&str> {
        self.structural_system.as_deref()
    }
    pub fn year_built(&self) -> Option<u16> {
        self.year_built
    }
    pub fn storeys(&self) -> Option<u16> {
        self.storeys
    }
    pub fn first_floor_elevation_m(&self) -> Option<f64> {
        self.first_floor_elevation_m
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum DomainError {
    NonFiniteCoordinate,
    LongitudeOutOfRange(f64),
    LatitudeOutOfRange(f64),
    InvalidReplacementValue,
    InvalidCurrencyCode(String),
    EmptyAssetId,
    EmptyAssetClass,
    InvalidStoreyCount,
    NonFiniteElevation,
}
impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFiniteCoordinate => write!(f, "coordinates must be finite"),
            Self::LongitudeOutOfRange(v) => write!(f, "longitude out of range: {v}"),
            Self::LatitudeOutOfRange(v) => write!(f, "latitude out of range: {v}"),
            Self::InvalidReplacementValue => {
                write!(f, "replacement value must be finite and positive")
            }
            Self::InvalidCurrencyCode(v) => write!(f, "invalid three-letter currency code: {v}"),
            Self::EmptyAssetId => write!(f, "asset id cannot be empty"),
            Self::EmptyAssetClass => write!(f, "asset class cannot be empty"),
            Self::InvalidStoreyCount => write!(f, "storey count must be greater than zero"),
            Self::NonFiniteElevation => write!(f, "first-floor elevation must be finite"),
        }
    }
}
impl std::error::Error for DomainError {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid_coordinates() {
        assert!(GeoPoint::new(181.0, 0.0).is_err());
        assert!(GeoPoint::new(0.0, f64::NAN).is_err());
    }
    #[test]
    fn leaves_unknown_attributes_missing() {
        let p = GeoPoint::new(73.0, 33.0).unwrap();
        let a = Asset::new("A-001", p, "residential").unwrap();
        assert!(a.replacement_value().is_none());
        assert!(a.construction_material().is_none());
    }
    #[test]
    fn rejects_invalid_value_and_currency() {
        assert!(ReplacementValue::new(-1.0, "PKR").is_err());
        assert!(ReplacementValue::new(100.0, "pkr").is_err());
    }
}
