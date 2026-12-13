//! Provenance-aware hazard raster contracts.
//!
//! This crate deliberately does not infer units, return periods, annual probabilities,
//! scenarios, or missing values. A sampled cell is an observation from a declared layer,
//! not a damage estimate or a validated risk result.

use crpa_domain::Hazard;
use crpa_spatial::{Crs, RasterGrid, Sample, SpatialError};
use std::fmt;

/// A typed hazard intensity measure. Units are fixed and never silently converted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HazardMeasure {
    /// Flood water depth above the declared reference surface.
    FloodDepth,
    /// Flood flow velocity.
    FloodVelocity,
    /// Near-surface wind gust speed.
    WindGust,
    /// Near-surface air temperature.
    AirTemperature,
    /// Burn probability for the declared time horizon.
    BurnProbability,
    /// Landslide susceptibility score, not an annual probability.
    LandslideSusceptibility,
    /// Standardized precipitation index.
    StandardizedPrecipitationIndex,
    /// Peak ground acceleration relative to standard gravity.
    PeakGroundAcceleration,
}

impl HazardMeasure {
    /// Exact canonical unit required for this measure.
    pub fn canonical_unit(self) -> &'static str {
        match self {
            Self::FloodDepth => "m",
            Self::FloodVelocity | Self::WindGust => "m/s",
            Self::AirTemperature => "degC",
            Self::BurnProbability | Self::LandslideSusceptibility
            | Self::StandardizedPrecipitationIndex => "1",
            Self::PeakGroundAcceleration => "g",
        }
    }

    /// Whether this intensity measure belongs to the supplied hazard family.
    pub fn compatible_hazard(self, hazard: Hazard) -> bool {
        matches!(
            (self, hazard),
            (Self::FloodDepth | Self::FloodVelocity, Hazard::Flood)
                | (Self::WindGust, Hazard::Wind)
                | (Self::AirTemperature, Hazard::Heat)
                | (Self::BurnProbability, Hazard::Wildfire)
                | (Self::LandslideSusceptibility, Hazard::Landslide)
                | (Self::StandardizedPrecipitationIndex, Hazard::Drought)
                | (Self::PeakGroundAcceleration, Hazard::Seismic)
        )
    }

    /// Validate a raw intensity against the supported physical/statistical domain.
    pub fn validate_value(self, value: f64) -> Result<(), HazardError> {
        if !value.is_finite() {
            return Err(HazardError::InvalidValue("sample is not finite".into()));
        }
        let valid = match self {
            Self::FloodDepth | Self::FloodVelocity | Self::WindGust
            | Self::BurnProbability | Self::LandslideSusceptibility
            | Self::PeakGroundAcceleration => value >= 0.0,
            Self::AirTemperature | Self::StandardizedPrecipitationIndex => true,
        };
        if !valid {
            return Err(HazardError::InvalidValue(format!(
                "negative value is outside the supported domain for {self:?}"
            )));
        }
        if matches!(self, Self::BurnProbability | Self::LandslideSusceptibility)
            && value > 1.0
        {
            return Err(HazardError::InvalidValue(format!(
                "{self:?} must be within [0, 1]"
            )));
        }
        Ok(())
    }
}

/// Temporal interpretation of a hazard layer. These alternatives are not interchangeable.
#[derive(Debug, Clone, PartialEq)]
pub enum TemporalBasis {
    /// Observed data bounded by inclusive ISO 8601 calendar dates (YYYY-MM-DD).
    Observed {
        /// First date represented by the layer.
        start_date: String,
        /// Last date represented by the layer.
        end_date: String,
    },
    /// Return-period scenario; this does not by itself define a complete event catalogue.
    ReturnPeriod {
        /// Return period in years; must be greater than one.
        years: f64,
    },
    /// Annual exceedance probability for the represented threshold.
    AnnualExceedanceProbability {
        /// Probability in (0, 1].
        probability: f64,
    },
    /// Conditional model scenario with an explicit identifier.
    Scenario {
        /// Scenario identifier, e.g. a named climate pathway and time slice.
        scenario_id: String,
    },
    /// Static susceptibility or categorical screening surface with no annual frequency.
    Static,
}

/// Metadata required to interpret and trace a hazard raster.
#[derive(Debug, Clone, PartialEq)]
pub struct HazardLayerMetadata {
    /// Stable layer identifier.
    pub layer_id: String,
    /// Hazard family.
    pub hazard: Hazard,
    /// Intensity measure represented by raster values.
    pub measure: HazardMeasure,
    /// Canonical unit; exact match required, no implicit conversion.
    pub unit: String,
    /// Dataset or service identifier.
    pub source_id: String,
    /// Dataset release, version, or retrieval identifier.
    pub dataset_version: String,
    /// License identifier or explicit "unknown".
    pub license: String,
    /// Declared raster CRS.
    pub crs: Crs,
    /// Temporal meaning of the raster.
    pub temporal_basis: TemporalBasis,
}

/// A validated hazard raster and its immutable interpretation metadata.
pub struct HazardLayer {
    metadata: HazardLayerMetadata,
    grid: RasterGrid,
}

/// State of an asset's sample from a hazard layer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HazardSampleState {
    /// Finite value in the declared measure and unit.
    Value(f64),
    /// Raster cell exists but is masked or marked NoData.
    NoData,
    /// Location falls outside raster coverage.
    OutsideCoverage,
}

/// Provenance-preserving result for one location and one hazard layer.
#[derive(Debug, Clone, PartialEq)]
pub struct HazardObservation {
    /// Source layer identifier.
    pub layer_id: String,
    /// Hazard family.
    pub hazard: Hazard,
    /// Intensity measure.
    pub measure: HazardMeasure,
    /// Unit associated with the value.
    pub unit: String,
    /// Sample coordinate in the layer's declared CRS.
    pub x: f64,
    /// Sample coordinate in the layer's declared CRS.
    pub y: f64,
    /// Sample result; missing coverage is never coerced to zero.
    pub state: HazardSampleState,
    /// Temporal interpretation.
    pub temporal_basis: TemporalBasis,
}

impl HazardLayer {
    /// Construct a layer only when metadata, units, hazard, and raster CRS agree.
    pub fn new(metadata: HazardLayerMetadata, grid: RasterGrid) -> Result<Self, HazardError> {
        if metadata.layer_id.trim().is_empty()
            || metadata.source_id.trim().is_empty()
            || metadata.dataset_version.trim().is_empty()
            || metadata.license.trim().is_empty()
        {
            return Err(HazardError::IncompleteProvenance);
        }
        if !metadata.measure.compatible_hazard(metadata.hazard) {
            return Err(HazardError::MeasureHazardMismatch);
        }
        if metadata.unit != metadata.measure.canonical_unit() {
            return Err(HazardError::UnitMismatch {
                expected: metadata.measure.canonical_unit().into(),
                received: metadata.unit.clone(),
            });
        }
        if metadata.crs != *grid.crs() {
            return Err(HazardError::CrsMismatch {
                metadata: metadata.crs.identifier(),
                raster: grid.crs().identifier(),
            });
        }
        validate_temporal_basis(&metadata.temporal_basis)?;
        Ok(Self { metadata, grid })
    }

    /// Layer metadata, including source and temporal interpretation.
    pub fn metadata(&self) -> &HazardLayerMetadata {
        &self.metadata
    }

    /// Sample a coordinate expressed in the raster's declared CRS.
    ///
    /// No coordinate transformation, interpolation, resampling, or NoData imputation
    /// occurs. The caller must transform coordinates explicitly before calling this.
    pub fn sample_at(&self, x: f64, y: f64) -> Result<HazardObservation, HazardError> {
        if !x.is_finite() || !y.is_finite() {
            return Err(HazardError::InvalidCoordinate);
        }
        let state = match self.grid.sample(x, y) {
            Sample::Value(value) => {
                self.metadata.measure.validate_value(value)?;
                HazardSampleState::Value(value)
            }
            Sample::NoData => HazardSampleState::NoData,
            Sample::OutsideCoverage => HazardSampleState::OutsideCoverage,
        };
        Ok(HazardObservation {
            layer_id: self.metadata.layer_id.clone(),
            hazard: self.metadata.hazard,
            measure: self.metadata.measure,
            unit: self.metadata.unit.clone(),
            x,
            y,
            state,
            temporal_basis: self.metadata.temporal_basis.clone(),
        })
    }
}

/// Validate temporal metadata without inferring dates, frequencies, or scenarios.
pub fn validate_temporal_basis(basis: &TemporalBasis) -> Result<(), HazardError> {
    match basis {
        TemporalBasis::Observed { start_date, end_date } => {
            if !is_iso_date(start_date) || !is_iso_date(end_date) || start_date > end_date {
                return Err(HazardError::InvalidTemporalBasis(
                    "observed dates must be ordered ISO 8601 calendar dates".into(),
                ));
            }
        }
        TemporalBasis::ReturnPeriod { years } => {
            if !years.is_finite() || *years <= 1.0 {
                return Err(HazardError::InvalidTemporalBasis(
                    "return period must be finite and greater than one year".into(),
                ));
            }
        }
        TemporalBasis::AnnualExceedanceProbability { probability } => {
            if !probability.is_finite() || *probability <= 0.0 || *probability > 1.0 {
                return Err(HazardError::InvalidTemporalBasis(
                    "annual exceedance probability must be in (0, 1]".into(),
                ));
            }
        }
        TemporalBasis::Scenario { scenario_id } if scenario_id.trim().is_empty() => {
            return Err(HazardError::InvalidTemporalBasis(
                "scenario identifier cannot be empty".into(),
            ));
        }
        TemporalBasis::Scenario { .. } | TemporalBasis::Static => {}
    }
    Ok(())
}

fn is_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes.iter().enumerate().all(|(i, b)| {
            if i == 4 || i == 7 { *b == b'-' } else { b.is_ascii_digit() }
        })
}

/// Hazard engine validation errors.
#[derive(Debug)]
pub enum HazardError {
    /// Required provenance fields are missing.
    IncompleteProvenance,
    /// Measure does not belong to the declared hazard family.
    MeasureHazardMismatch,
    /// Supplied unit differs from the canonical unit.
    UnitMismatch { expected: String, received: String },
    /// Metadata CRS and raster CRS differ.
    CrsMismatch { metadata: String, raster: String },
    /// Temporal metadata is invalid or ambiguous.
    InvalidTemporalBasis(String),
    /// A sampled intensity is outside its supported physical domain.
    InvalidValue(String),
    /// Sample coordinate is not finite.
    InvalidCoordinate,
    /// Spatial sampling returned an error.
    Spatial(SpatialError),
}

impl fmt::Display for HazardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IncompleteProvenance => write!(f, "hazard layer provenance is incomplete"),
            Self::MeasureHazardMismatch => write!(f, "measure is incompatible with hazard family"),
            Self::UnitMismatch { expected, received } => {
                write!(f, "unit mismatch: expected {expected}, received {received}")
            }
            Self::CrsMismatch { metadata, raster } => {
                write!(f, "CRS mismatch: metadata {metadata}, raster {raster}")
            }
            Self::InvalidTemporalBasis(message) => write!(f, "invalid temporal basis: {message}"),
            Self::InvalidValue(message) => write!(f, "invalid hazard value: {message}"),
            Self::InvalidCoordinate => write!(f, "sample coordinate must be finite"),
            Self::Spatial(error) => write!(f, "spatial sampling error: {error}"),
        }
    }
}

impl std::error::Error for HazardError {}

impl From<SpatialError> for HazardError {
    fn from(value: SpatialError) -> Self {
        Self::Spatial(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn metadata(measure: HazardMeasure, temporal_basis: TemporalBasis) -> HazardLayerMetadata {
        HazardLayerMetadata {
            layer_id: "flood-depth-rp100".into(),
            hazard: Hazard::Flood,
            measure,
            unit: measure.canonical_unit().into(),
            source_id: "test-dataset".into(),
            dataset_version: "v1".into(),
            license: "CC-BY-4.0".into(),
            crs: Crs::wgs84(),
            temporal_basis,
        }
    }

    fn grid(values: Vec<f64>, nodata: Option<f64>) -> RasterGrid {
        RasterGrid::new(Crs::wgs84(), 2, 2, 0.0, 2.0, 1.0, -1.0, nodata, values).unwrap()
    }

    #[test]
    fn samples_value_with_provenance() {
        let layer = HazardLayer::new(
            metadata(HazardMeasure::FloodDepth, TemporalBasis::ReturnPeriod { years: 100.0 }),
            grid(vec![1.5, 2.0, 0.0, 3.0], None),
        ).unwrap();
        let observation = layer.sample_at(0.5, 1.5).unwrap();
        assert_eq!(observation.state, HazardSampleState::Value(1.5));
        assert_eq!(observation.layer_id, "flood-depth-rp100");
        assert_eq!(observation.unit, "m");
    }

    #[test]
    fn preserves_nodata_and_outside_coverage() {
        let layer = HazardLayer::new(
            metadata(HazardMeasure::FloodDepth, TemporalBasis::Static),
            grid(vec![-9999.0, 2.0, 0.0, 3.0], Some(-9999.0)),
        ).unwrap();
        assert_eq!(layer.sample_at(0.5, 1.5).unwrap().state, HazardSampleState::NoData);
        assert_eq!(layer.sample_at(5.0, 5.0).unwrap().state, HazardSampleState::OutsideCoverage);
    }

    #[test]
    fn rejects_unit_or_measure_mismatch() {
        let mut wrong_unit = metadata(HazardMeasure::FloodDepth, TemporalBasis::Static);
        wrong_unit.unit = "ft".into();
        assert!(matches!(HazardLayer::new(wrong_unit, grid(vec![1.0; 4], None)), Err(HazardError::UnitMismatch { .. })));

        let wrong_measure = metadata(HazardMeasure::WindGust, TemporalBasis::Static);
        assert!(matches!(HazardLayer::new(wrong_measure, grid(vec![1.0; 4], None)), Err(HazardError::MeasureHazardMismatch)));
    }

    #[test]
    fn rejects_invalid_probability_and_return_period() {
        assert!(matches!(
            HazardLayer::new(metadata(HazardMeasure::FloodDepth, TemporalBasis::ReturnPeriod { years: 1.0 }), grid(vec![1.0; 4], None)),
            Err(HazardError::InvalidTemporalBasis(_))
        ));
        assert!(matches!(
            HazardLayer::new(metadata(HazardMeasure::FloodDepth, TemporalBasis::AnnualExceedanceProbability { probability: 1.2 }), grid(vec![1.0; 4], None)),
            Err(HazardError::InvalidTemporalBasis(_))
        ));
    }

    #[test]
    fn rejects_physically_invalid_samples() {
        let layer = HazardLayer::new(
            metadata(HazardMeasure::FloodDepth, TemporalBasis::Static),
            grid(vec![-0.2, 2.0, 0.0, 3.0], None),
        ).unwrap();
        assert!(matches!(layer.sample_at(0.5, 1.5), Err(HazardError::InvalidValue(_))));
    }

    #[test]
    fn validates_observation_date_order() {
        let result = HazardLayer::new(
            metadata(HazardMeasure::FloodDepth, TemporalBasis::Observed {
                start_date: "2025-08-02".into(),
                end_date: "2025-07-31".into(),
            }),
            grid(vec![1.0; 4], None),
        );
        assert!(matches!(result, Err(HazardError::InvalidTemporalBasis(_))));
    }
}
