//! Core domain types for CRPA Next. No hazard model or vulnerability defaults live here.
use std::fmt;

/// WGS84 geographic position in decimal degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeoPoint {
    /// Latitude in [-90, 90].
    pub latitude: f64,
    /// Longitude in [-180, 180].
    pub longitude: f64,
}
impl GeoPoint {
    /// Construct a point, rejecting non-finite and out-of-range coordinates.
    pub fn new(latitude: f64, longitude: f64) -> Result<Self, DomainError> {
        if !latitude.is_finite() || !longitude.is_finite() { return Err(DomainError::NonFiniteCoordinate); }
        if !(-90.0..=90.0).contains(&latitude) { return Err(DomainError::LatitudeOutOfRange); }
        if !(-180.0..=180.0).contains(&longitude) { return Err(DomainError::LongitudeOutOfRange); }
        Ok(Self { latitude, longitude })
    }
}

/// Monetary value in a declared ISO 4217 currency.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Money {
    /// Non-negative amount in major currency units.
    pub amount: f64,
    /// Three uppercase ASCII currency letters.
    pub currency: [char; 3],
}
impl Money {
    /// Construct a finite, non-negative monetary value.
    pub fn new(amount: f64, currency: [char; 3]) -> Result<Self, DomainError> {
        if !amount.is_finite() { return Err(DomainError::NonFiniteAmount); }
        if amount < 0.0 { return Err(DomainError::NegativeAmount); }
        if !currency.iter().all(|c| c.is_ascii_uppercase()) { return Err(DomainError::InvalidCurrencyCode); }
        Ok(Self { amount, currency })
    }
}

/// Broad physical asset archetype.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetClass { /// Residential building.
    Residential, /// Commercial building.
    Commercial, /// Industrial facility.
    Industrial, /// Transport infrastructure.
    TransportInfrastructure, /// Utility infrastructure.
    UtilityInfrastructure, /// Other; applicability must be checked explicitly.
    Other }

/// Minimum asset record. Missing optional attributes remain missing.
#[derive(Debug, Clone, PartialEq)]
pub struct Asset {
    /// Stable user-supplied identifier.
    pub id: String,
    /// WGS84 location.
    pub location: GeoPoint,
    /// Broad asset class.
    pub class: AssetClass,
    /// Replacement value, if known.
    pub replacement_value: Option<Money>,
    /// Structural system/material as supplied.
    pub structural_system: Option<String>,
    /// Construction year, if known.
    pub year_built: Option<u16>,
    /// Number of storeys, if known.
    pub storeys: Option<u16>,
    /// First-floor elevation in metres, if known.
    pub first_floor_elevation_m: Option<f64>,
    /// Required vertical datum when elevation is supplied.
    pub vertical_datum: Option<String>,
}
impl Asset {
    /// Validate identity and optional physical attributes.
    pub fn validate(&self) -> Result<(), DomainError> {
        if self.id.trim().is_empty() { return Err(DomainError::EmptyAssetId); }
        if self.structural_system.as_ref().is_some_and(|s| s.trim().is_empty()) { return Err(DomainError::EmptyStructuralSystem); }
        if self.first_floor_elevation_m.is_some_and(|v| !v.is_finite()) { return Err(DomainError::NonFiniteElevation); }
        if self.first_floor_elevation_m.is_some() && self.vertical_datum.as_ref().is_none_or(|d| d.trim().is_empty()) {
            return Err(DomainError::MissingVerticalDatum);
        }
        Ok(())
    }
}

/// Hazard families on the product roadmap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Hazard { /// Flood.
    Flood, /// Wind.
    Wind, /// Extreme heat.
    Heat, /// Wildfire.
    Wildfire, /// Landslide.
    Landslide, /// Drought.
    Drought, /// Earthquake.
    Seismic }

/// Provenance-aware hazard intensity.
#[derive(Debug, Clone, PartialEq)]
pub struct HazardIntensity {
    /// Hazard family.
    pub hazard: Hazard,
    /// Machine-readable measure.
    pub measure: String,
    /// Numeric intensity.
    pub value: f64,
    /// Unit.
    pub unit: String,
    /// Dataset or model identifier.
    pub source_id: String,
}
impl HazardIntensity {
    /// Validate value and required metadata.
    pub fn validate(&self) -> Result<(), DomainError> {
        if !self.value.is_finite() { return Err(DomainError::NonFiniteIntensity); }
        if self.measure.trim().is_empty() || self.unit.trim().is_empty() || self.source_id.trim().is_empty() {
            return Err(DomainError::IncompleteIntensityMetadata);
        }
        Ok(())
    }
}

/// Evidence state of a model or function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvidenceStatus {
    /// Documented but not empirically validated.
    Documented,
    /// Validated for a declared applicability domain.
    Validated,
    /// Validated only for a restricted domain.
    ConditionallyValidated,
    /// Exploratory only.
    Experimental,
    /// Rejected or superseded.
    Retired,
}

/// Strength of an output claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaimLevel {
    /// Hazard/exposure screening.
    Screening,
    /// Conditional scenario consequence.
    ScenarioEstimate,
    /// Annualized expected loss.
    AnnualizedLoss,
    /// Exceedance-probability loss.
    ExceedanceLoss,
}
impl ClaimLevel {
    /// Annualized and exceedance claims require empirical validation evidence.
    pub fn requires_validation(self) -> bool {
        matches!(self, Self::AnnualizedLoss | Self::ExceedanceLoss)
    }
}

/// Validation result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationOutcome { /// Not assessed.
    NotAssessed, /// Passed in documented applicability.
    Passed, /// Failed or insufficient evidence.
    Failed, /// Partial coverage or restricted applicability.
    Partial }

/// Domain validation errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DomainError {
    /// NaN or infinite coordinate.
    NonFiniteCoordinate,
    /// Latitude outside [-90, 90].
    LatitudeOutOfRange,
    /// Longitude outside [-180, 180].
    LongitudeOutOfRange,
    /// Non-finite monetary amount.
    NonFiniteAmount,
    /// Negative monetary amount.
    NegativeAmount,
    /// Invalid currency code.
    InvalidCurrencyCode,
    /// Blank asset identifier.
    EmptyAssetId,
    /// Blank structural-system value.
    EmptyStructuralSystem,
    /// Non-finite elevation.
    NonFiniteElevation,
    /// Elevation supplied without datum.
    MissingVerticalDatum,
    /// Non-finite hazard intensity.
    NonFiniteIntensity,
    /// Missing intensity metadata.
    IncompleteIntensityMetadata,
}
impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{self:?}") }
}
impl std::error::Error for DomainError {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rejects_invalid_coordinates() {
        assert_eq!(GeoPoint::new(91.0, 0.0), Err(DomainError::LatitudeOutOfRange));
        assert_eq!(GeoPoint::new(0.0, f64::NAN), Err(DomainError::NonFiniteCoordinate));
    }
    #[test] fn accepts_valid_coordinates() {
        assert_eq!(GeoPoint::new(33.7, 73.0), Ok(GeoPoint { latitude: 33.7, longitude: 73.0 }));
    }
    #[test] fn rejects_negative_money() {
        assert_eq!(Money::new(-1.0, ['P', 'K', 'R']), Err(DomainError::NegativeAmount));
    }
    #[test] fn elevation_requires_datum() {
        let asset = Asset { id: "A-01".into(), location: GeoPoint::new(33.7, 73.0).unwrap(),
            class: AssetClass::Residential, replacement_value: None, structural_system: None,
            year_built: None, storeys: None, first_floor_elevation_m: Some(2.0), vertical_datum: None };
        assert_eq!(asset.validate(), Err(DomainError::MissingVerticalDatum));
    }
    #[test] fn probabilistic_claims_require_validation() {
        assert!(!ClaimLevel::Screening.requires_validation());
        assert!(!ClaimLevel::ScenarioEstimate.requires_validation());
        assert!(ClaimLevel::AnnualizedLoss.requires_validation());
        assert!(ClaimLevel::ExceedanceLoss.requires_validation());
    }
}
