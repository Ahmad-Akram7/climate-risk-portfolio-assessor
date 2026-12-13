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
