//! GDAL-backed geospatial I/O for CRPA Next.
//!
//! Raster values are returned in their stored numeric representation. This module does
//! not apply scale/offset, resample, interpolate, impute NoData, or infer hazard units.
//! Coordinate transforms are explicit and use the CRS definitions stored in the datasets.

use gdal::spatial_ref::{CoordTransform, SpatialRef};
use gdal::vector::LayerAccess;
use gdal::Dataset;
use serde_json::Value as JsonValue;
use std::path::Path;
use std::{error::Error, fmt};

/// Errors returned by file-backed geospatial operations.
#[derive(Debug)]
pub enum GeoDataError {
    /// GDAL or PROJ returned an error.
    Gdal(String),
    /// A dataset has no usable CRS or geotransform.
    MissingSpatialMetadata(String),
    /// Requested raster band does not exist.
    InvalidBand(usize),
    /// Coordinate or raster geometry is invalid.
    InvalidGeometry(String),
    /// GeoPackage layer could not be read.
    InvalidVectorLayer(String),
}
impl fmt::Display for GeoDataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Gdal(s) => write!(f, "GDAL/PROJ error: {s}"),
            Self::MissingSpatialMetadata(s) => write!(f, "missing spatial metadata: {s}"),
            Self::InvalidBand(n) => write!(f, "raster band {n} does not exist"),
            Self::InvalidGeometry(s) => write!(f, "invalid geospatial geometry: {s}"),
            Self::InvalidVectorLayer(s) => write!(f, "invalid vector layer: {s}"),
        }
    }
}
impl Error for GeoDataError {}
impl From<gdal::errors::GdalError> for GeoDataError {
    fn from(value: gdal::errors::GdalError) -> Self { Self::Gdal(value.to_string()) }
}

/// Dataset CRS and affine georeferencing metadata.
#[derive(Debug, Clone, PartialEq)]
pub struct RasterMetadata {
    /// Raster width in pixels.
    pub width: usize,
    /// Raster height in pixels.
    pub height: usize,
    /// One-based GDAL band number.
    pub band: usize,
    /// Dataset CRS as WKT.
    pub crs_wkt: String,
    /// GDAL affine transform [origin_x, pixel_x, row_x, origin_y, pixel_y, row_y].
    pub geotransform: [f64; 6],
    /// Stored band NoData marker, if defined.
    pub nodata: Option<f64>,
    /// Stored band scale metadata; deliberately not applied.
    pub scale: Option<f64>,
    /// Stored band offset metadata; deliberately not applied.
    pub offset: Option<f64>,
    /// Dataset driver short name.
    pub driver: String,
}

/// Result of sampling a GDAL raster at a coordinate already expressed in raster CRS.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RasterSample {
    /// Raw stored cell value.
    Value(f64),
    /// Cell is masked, non-finite, or equals the NoData marker.
    NoData,
    /// Coordinate lies outside the raster.
    OutsideCoverage,
}

/// Open a raster and extract metadata for a selected one-based band.
pub fn raster_metadata(path: impl AsRef<Path>, band_index: usize) -> Result<RasterMetadata, GeoDataError> {
    let dataset = Dataset::open(path)?;
    let (width, height) = dataset.raster_size();
    let band = dataset.rasterband(band_index).map_err(|_| GeoDataError::InvalidBand(band_index))?;
    let crs_wkt = dataset.projection();
    if crs_wkt.trim().is_empty() {
        return Err(GeoDataError::MissingSpatialMetadata("raster CRS is empty".into()));
    }
    Ok(RasterMetadata {
        width, height, band: band_index, crs_wkt,
        geotransform: dataset.geo_transform()?,
        nodata: band.no_data_value(),
        scale: band.scale(),
        offset: band.offset(),
        driver: dataset.driver().short_name(),
    })
}

/// Sample the containing raster cell without interpolation or implicit reprojection.
///
/// The full affine transform is inverted, so rotated grids are handled. The returned
/// value is the stored value; scale and offset are metadata only and are not applied.
pub fn sample_raster(
    path: impl AsRef<Path>, band_index: usize, x: f64, y: f64,
) -> Result<RasterSample, GeoDataError> {
    if !x.is_finite() || !y.is_finite() {
        return Err(GeoDataError::InvalidGeometry("sample coordinate must be finite".into()));
    }
    let dataset = Dataset::open(path)?;
    let (width, height) = dataset.raster_size();
    let gt = dataset.geo_transform()?;
    let det = gt[1] * gt[5] - gt[2] * gt[4];
    if !det.is_finite() || det.abs() <= f64::EPSILON {
        return Err(GeoDataError::InvalidGeometry("raster affine transform is singular".into()));
    }
    let dx = x - gt[0];
    let dy = y - gt[3];
    let col_f = (gt[5] * dx - gt[2] * dy) / det;
    let row_f = (-gt[4] * dx + gt[1] * dy) / det;
    if col_f < 0.0 || row_f < 0.0 || col_f >= width as f64 || row_f >= height as f64 {
        return Ok(RasterSample::OutsideCoverage);
    }
    let col = col_f.floor() as isize;
    let row = row_f.floor() as isize;
    let band = dataset.rasterband(band_index).map_err(|_| GeoDataError::InvalidBand(band_index))?;
    let buffer = band.read_as::<f64>((col, row), (1, 1), (1, 1), None)?;
    let value = buffer.data()[0];
    if !value.is_finite() || band.no_data_value().is_some_and(|n| value == n) {
        Ok(RasterSample::NoData)
    } else {
        Ok(RasterSample::Value(value))
    }
}

/// Transform one coordinate using the source and target CRS explicitly supplied by caller.
pub fn transform_xy(
    x: f64, y: f64, source_wkt: &str, target_wkt: &str,
) -> Result<(f64, f64), GeoDataError> {
    if !x.is_finite() || !y.is_finite() {
        return Err(GeoDataError::InvalidGeometry("coordinate must be finite".into()));
    }
    let source = SpatialRef::from_wkt(source_wkt)?;
    let target = SpatialRef::from_wkt(target_wkt)?;
    let operation = CoordTransform::new(&source, &target)?;
    let mut xs = [x];
    let mut ys = [y];
    let mut zs = [0.0];
    operation.transform_coords(&mut xs, &mut ys, &mut zs)?;
    if !xs[0].is_finite() || !ys[0].is_finite() {
        return Err(GeoDataError::InvalidGeometry("PROJ returned a non-finite coordinate".into()));
    }
    Ok((xs[0], ys[0]))
}

/// One GeoPackage layer inventory record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeoPackageLayerInfo {
    /// Layer name.
    pub name: String,
    /// Number of features reported by GDAL.
    pub feature_count: u64,
    /// Layer geometry type name.
    pub geometry_type: String,
    /// Layer CRS in WKT, when present.
    pub crs_wkt: Option<String>,
}

/// Inspect the layers in a GeoPackage. No geometry is altered or reprojected.
pub fn inspect_geopackage(path: impl AsRef<Path>) -> Result<Vec<GeoPackageLayerInfo>, GeoDataError> {
    let dataset = Dataset::open(path)?;
    let mut layers = Vec::new();
    for index in 0..dataset.layer_count() {
        let layer = dataset.layer(index)?;
        let crs_wkt = layer.spatial_ref().map(|s| s.to_wkt()).transpose()?;
        layers.push(GeoPackageLayerInfo {
            name: layer.name(),
            feature_count: layer.feature_count(),
            geometry_type: format!("{:?}", layer.defn().geometry_type()),
            crs_wkt,
        });
    }
    Ok(layers)
}

/// Read a GeoPackage layer as a GeoJSON FeatureCollection, retaining FIDs and properties.
///
/// GDAL performs format decoding only. No CRS conversion, geometry repair, filtering,
/// or attribute inference is applied.
pub fn geopackage_layer_geojson(
    path: impl AsRef<Path>, layer_name: &str,
) -> Result<JsonValue, GeoDataError> {
    let dataset = Dataset::open(path)?;
    let mut layer = dataset.layer_by_name(layer_name)
        .map_err(|e| GeoDataError::InvalidVectorLayer(e.to_string()))?;
    let mut features = Vec::new();
    for feature in layer.features() {
        let id = feature.fid().ok_or_else(|| GeoDataError::InvalidVectorLayer(
            "feature has no stable FID".into()
        ))?;
        let geometry = feature.geometry().ok_or_else(|| GeoDataError::InvalidVectorLayer(
            format!("feature {id} has no geometry")
        ))?;
        let geometry_json: JsonValue = serde_json::from_str(&geometry.json()?)
            .map_err(|e| GeoDataError::InvalidVectorLayer(e.to_string()))?;
        let mut properties = serde_json::Map::new();
        for (name, value) in feature.fields() {
            let json_value = match value {
                None => JsonValue::Null,
                Some(gdal::vector::FieldValue::IntegerValue(v)) => serde_json::json!(v),
                Some(gdal::vector::FieldValue::Integer64Value(v)) => serde_json::json!(v),
                Some(gdal::vector::FieldValue::RealValue(v)) => {
                    serde_json::Number::from_f64(v).map(JsonValue::Number).unwrap_or(JsonValue::Null)
                }
                Some(gdal::vector::FieldValue::StringValue(v)) => JsonValue::String(v),
                Some(other) => JsonValue::String(format!("{other:?}")),
            };
            properties.insert(name, json_value);
        }
        features.push(serde_json::json!({
            "type": "Feature", "id": id, "geometry": geometry_json,
            "properties": properties
        }));
    }
    Ok(serde_json::json!({ "type": "FeatureCollection", "features": features }))
}

/// Interpretation metadata required before a raster can be used as a hazard layer.
#[derive(Debug, Clone, PartialEq)]
pub struct FileHazardMetadata {
    /// Stable identifier for this configured layer.
    pub layer_id: String,
    /// Hazard family represented by the layer.
    pub hazard: crpa_domain::Hazard,
    /// Physical or statistical measure represented by the stored cells.
    pub measure: crpa_hazards::HazardMeasure,
    /// Unit represented by the stored cells; must match the measure's canonical unit.
    pub unit: String,
    /// Provider or dataset identifier.
    pub source_id: String,
    /// Dataset release or retrieval version.
    pub dataset_version: String,
    /// License identifier or explicit "unknown".
    pub license: String,
    /// Temporal interpretation; never inferred from a filename.
    pub temporal_basis: crpa_hazards::TemporalBasis,
}

/// WGS84 point record supplied by the asset ingestion layer.
#[derive(Debug, Clone, PartialEq)]
pub struct Wgs84AssetLocation {
    /// Stable identifier from the asset register.
    pub asset_id: String,
    /// Longitude in decimal degrees.
    pub longitude: f64,
    /// Latitude in decimal degrees.
    pub latitude: f64,
}

/// One asset's sample from a file-backed hazard raster.
#[derive(Debug, Clone, PartialEq)]
pub struct AssetHazardSample {
    /// Stable asset identifier supplied by the caller.
    pub asset_id: String,
    /// Configured hazard layer identifier.
    pub layer_id: String,
    /// Hazard family.
    pub hazard: crpa_domain::Hazard,
    /// Intensity measure.
    pub measure: crpa_hazards::HazardMeasure,
    /// Declared unit.
    pub unit: String,
    /// Raster cell value in the source file's stored numeric representation.
    pub sample: RasterSample,
    /// X coordinate in the raster's native CRS.
    pub raster_x: f64,
    /// Y coordinate in the raster's native CRS.
    pub raster_y: f64,
    /// Temporal interpretation supplied by the layer manifest.
    pub temporal_basis: crpa_hazards::TemporalBasis,
    /// SHA-256 digest of the primary raster file.
    pub primary_file_sha256: String,
}

/// Validate interpretation metadata before any raster bytes are opened.
pub fn validate_file_hazard_metadata(metadata: &FileHazardMetadata) -> Result<(), GeoDataError> {
    if metadata.layer_id.trim().is_empty()
        || metadata.source_id.trim().is_empty()
        || metadata.dataset_version.trim().is_empty()
        || metadata.license.trim().is_empty()
    {
        return Err(GeoDataError::InvalidGeometry("hazard layer provenance fields cannot be blank".into()));
    }
    if !metadata.measure.compatible_hazard(metadata.hazard) {
        return Err(GeoDataError::InvalidGeometry("hazard family and intensity measure are incompatible".into()));
    }
    crpa_hazards::validate_temporal_basis(&metadata.temporal_basis)
        .map_err(|e| GeoDataError::InvalidGeometry(e.to_string()))?;
    if metadata.unit != metadata.measure.canonical_unit() {
        return Err(GeoDataError::InvalidGeometry(format!(
            "unit mismatch for {:?}: expected {}, received {}",
            metadata.measure, metadata.measure.canonical_unit(), metadata.unit
        )));
    }
    Ok(())
}

/// Open a raster with explicit hazard interpretation and reproducible file provenance.
///
/// The layer's physical meaning is never inferred from filenames, band descriptions,
/// or numeric ranges. The caller must declare hazard, measure, unit, source, version,
/// license, and temporal basis. Values remain raw stored values: GDAL scale/offset are
/// exposed in raster metadata and are not applied by this adapter.
pub struct FileHazardLayer {
    path: std::path::PathBuf,
    band: usize,
    raster: RasterMetadata,
    metadata: FileHazardMetadata,
    sha256: String,
}
impl FileHazardLayer {
    /// Open and validate a file-backed hazard layer.
    pub fn open(
        path: impl AsRef<Path>,
        band: usize,
        metadata: FileHazardMetadata,
    ) -> Result<Self, GeoDataError> {
        validate_file_hazard_metadata(&metadata)?;
        let raster = raster_metadata(&path, band)?;
        let sha256 = sha256_file(&path)?;
        Ok(Self {
            path: path.as_ref().to_path_buf(),
            band,
            raster,
            metadata,
            sha256,
        })
    }

    /// Raster metadata, including native CRS and un-applied scale/offset.
    pub fn raster_metadata(&self) -> &RasterMetadata { &self.raster }

    /// Explicit hazard interpretation and source metadata.
    pub fn metadata(&self) -> &FileHazardMetadata { &self.metadata }

    /// SHA-256 digest of the primary raster file.
    pub fn sha256(&self) -> &str { &self.sha256 }

    /// Sample a batch of asset locations, preserving input order.
    ///
    /// The operation is all-or-nothing: an invalid coordinate or transformation error
    /// returns an error rather than a partially populated batch. NoData and outside
    /// coverage are valid per-asset sample states and remain in the returned records.
    pub fn sample_many_wgs84(
        &self,
        assets: &[Wgs84AssetLocation],
    ) -> Result<Vec<AssetHazardSample>, GeoDataError> {
        let mut seen = std::collections::HashSet::with_capacity(assets.len());
        for asset in assets {
            if !seen.insert(asset.asset_id.as_str()) {
                return Err(GeoDataError::InvalidGeometry(format!(
                    "duplicate asset identifier in batch: {}", asset.asset_id
                )));
            }
        }
        let mut output = Vec::with_capacity(assets.len());
        for asset in assets {
            output.push(self.sample_wgs84(
                &asset.asset_id, asset.longitude, asset.latitude
            )?);
        }
        Ok(output)
    }

    /// Sample a WGS84 asset coordinate after explicit PROJ transformation.
    ///
    /// Axis order is longitude/latitude at the input boundary. Sampling uses nearest
    /// containing cell, not interpolation. NoData and outside coverage remain distinct.
    pub fn sample_wgs84(
        &self,
        asset_id: &str,
        longitude: f64,
        latitude: f64,
    ) -> Result<AssetHazardSample, GeoDataError> {
        if asset_id.trim().is_empty() {
            return Err(GeoDataError::InvalidGeometry("asset identifier cannot be blank".into()));
        }
        if !longitude.is_finite() || !latitude.is_finite()
            || !(-180.0..=180.0).contains(&longitude)
            || !(-90.0..=90.0).contains(&latitude)
        {
            return Err(GeoDataError::InvalidGeometry("invalid WGS84 longitude/latitude".into()));
        }
        let mut source = SpatialRef::from_epsg(4326)?;
        source.set_axis_mapping_strategy(gdal::spatial_ref::AxisMappingStrategy::TraditionalGisOrder);
        let mut target = SpatialRef::from_wkt(&self.raster.crs_wkt)?;
        target.set_axis_mapping_strategy(gdal::spatial_ref::AxisMappingStrategy::TraditionalGisOrder);
        let operation = CoordTransform::new(&source, &target)?;
        let mut xs = [longitude];
        let mut ys = [latitude];
        let mut zs = [0.0];
        operation.transform_coords(&mut xs, &mut ys, &mut zs)?;
        if !xs[0].is_finite() || !ys[0].is_finite() {
            return Err(GeoDataError::InvalidGeometry("PROJ returned a non-finite coordinate".into()));
        }
        let sample = sample_raster(&self.path, self.band, xs[0], ys[0])?;
        if let RasterSample::Value(value) = sample {
            self.metadata.measure.validate_value(value)
                .map_err(|e| GeoDataError::InvalidGeometry(e.to_string()))?;
        }
        Ok(AssetHazardSample {
            asset_id: asset_id.into(),
            layer_id: self.metadata.layer_id.clone(),
            hazard: self.metadata.hazard,
            measure: self.metadata.measure,
            unit: self.metadata.unit.clone(),
            sample,
            raster_x: xs[0],
            raster_y: ys[0],
            temporal_basis: self.metadata.temporal_basis.clone(),
            primary_file_sha256: self.sha256.clone(),
        })
    }
}

/// Calculate a streaming SHA-256 digest for a primary dataset file.
pub fn sha256_file(path: impl AsRef<Path>) -> Result<String, GeoDataError> {
    use std::io::Read;
    use sha2::Digest;
    let mut file = std::fs::File::open(path).map_err(|e| GeoDataError::Gdal(e.to_string()))?;
    let mut hasher = sha2::Sha256::new();
    let mut buffer = [0_u8; 1024 * 1024];
    loop {
        let count = file.read(&mut buffer).map_err(|e| GeoDataError::Gdal(e.to_string()))?;
        if count == 0 { break; }
        hasher.update(&buffer[..count]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

#[cfg(test)]
mod file_hazard_metadata_tests {
    use super::*;

    fn valid_metadata() -> FileHazardMetadata {
        FileHazardMetadata {
            layer_id: "jrc-glofas-rp100".into(),
            hazard: crpa_domain::Hazard::Flood,
            measure: crpa_hazards::HazardMeasure::FloodDepth,
            unit: "m".into(),
            source_id: "JRC/CEMS_GLOFAS/FloodHazard/v2_1".into(),
            dataset_version: "2.1".into(),
            license: "Copernicus/JRC; attribution required per source terms".into(),
            temporal_basis: crpa_hazards::TemporalBasis::ReturnPeriod { years: 100.0 },
        }
    }

    #[test]
    fn accepts_explicit_flood_depth_metadata() {
        assert!(validate_file_hazard_metadata(&valid_metadata()).is_ok());
    }

    #[test]
    fn rejects_unit_mismatch() {
        let mut metadata = valid_metadata();
        metadata.unit = "cm".into();
        assert!(validate_file_hazard_metadata(&metadata).is_err());
    }

    #[test]
    fn rejects_measure_from_another_hazard_family() {
        let mut metadata = valid_metadata();
        metadata.measure = crpa_hazards::HazardMeasure::WindGust;
        metadata.unit = "m/s".into();
        assert!(validate_file_hazard_metadata(&metadata).is_err());
    }

    #[test]
    fn rejects_invalid_return_period() {
        let mut metadata = valid_metadata();
        metadata.temporal_basis = crpa_hazards::TemporalBasis::ReturnPeriod { years: 1.0 };
        assert!(validate_file_hazard_metadata(&metadata).is_err());
    }
}

#[cfg(test)]
mod asset_batch_tests {
    use super::*;

    #[test]
    fn rejects_duplicate_asset_ids_in_batch_before_sampling() {
        let metadata = FileHazardMetadata {
            layer_id: "test".into(),
            hazard: crpa_domain::Hazard::Flood,
            measure: crpa_hazards::HazardMeasure::FloodDepth,
            unit: "m".into(),
            source_id: "test-source".into(),
            dataset_version: "1".into(),
            license: "unknown".into(),
            temporal_basis: crpa_hazards::TemporalBasis::Static,
        };
        let layer = FileHazardLayer {
            path: std::path::PathBuf::from("/path/that/must/not/be/opened.tif"),
            band: 1,
            raster: RasterMetadata {
                width: 1, height: 1, band: 1, crs_wkt: "test".into(),
                geotransform: [0.0, 1.0, 0.0, 0.0, 0.0, -1.0],
                nodata: None, scale: None, offset: None, driver: "GTiff".into(),
            },
            metadata,
            sha256: "test".into(),
        };
        let assets = vec![
            Wgs84AssetLocation { asset_id: "A-1".into(), longitude: 73.0, latitude: 33.7 },
            Wgs84AssetLocation { asset_id: "A-1".into(), longitude: 73.1, latitude: 33.8 },
        ];
        let result = layer.sample_many_wgs84(&assets);
        assert!(matches!(result, Err(GeoDataError::InvalidGeometry(message)) if message.contains("duplicate")));
    }

}
