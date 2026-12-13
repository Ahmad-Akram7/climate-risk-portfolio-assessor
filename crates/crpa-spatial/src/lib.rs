//! Spatial contracts for CRPA Next.
//!
//! Coordinates are never reprojected implicitly. Raster samples distinguish valid
//! values, NoData, and out-of-coverage locations. Vector ingestion currently accepts
//! GeoJSON Point features with WGS 84 coordinates only.
use crpa_domain::{Asset, GeoPoint};
use geojson::{GeoJson, Value};
use rstar::{RTree, RTreeObject, AABB};
use std::collections::HashSet;
use std::fmt;

/// A declared coordinate reference system. The authority identifier is explicit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crs {
    /// Authority name, normally "EPSG".
    pub authority: String,
    /// Authority code, for example 4326.
    pub code: u32,
    /// Human-readable coordinate order and units.
    pub axis_contract: String,
}
impl Crs {
    /// WGS 84 longitude/latitude in decimal degrees.
    pub fn wgs84() -> Self {
        Self { authority: "EPSG".into(), code: 4326, axis_contract: "longitude,latitude; degrees".into() }
    }
    /// Stable authority identifier.
    pub fn identifier(&self) -> String { format!("{}:{}", self.authority, self.code) }
}

/// Errors at the spatial boundary.
#[derive(Debug)]
pub enum SpatialError {
    /// Invalid CRS declaration or unsupported operation.
    Crs(String),
    /// Invalid or unsupported GeoJSON.
    GeoJson(String),
    /// Duplicate feature identifier.
    DuplicateId(String),
    /// Invalid point coordinate.
    Coordinate(String),
    /// Raster dimensions or georeferencing are invalid.
    InvalidRaster(String),
}
impl fmt::Display for SpatialError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Crs(s) => write!(f, "CRS error: {s}"),
            Self::GeoJson(s) => write!(f, "GeoJSON error: {s}"),
            Self::DuplicateId(s) => write!(f, "duplicate feature id: {s}"),
            Self::Coordinate(s) => write!(f, "coordinate error: {s}"),
            Self::InvalidRaster(s) => write!(f, "invalid raster: {s}"),
        }
    }
}
impl std::error::Error for SpatialError {}

/// A transformation request. Source and target CRS must be explicitly declared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransformSpec {
    /// Input coordinate reference system.
    pub source: Crs,
    /// Requested output coordinate reference system.
    pub target: Crs,
    /// PROJ operation or pipeline identifier, if fixed by the caller.
    pub operation: Option<String>,
}
impl TransformSpec {
    /// Validate that an identity transform is truly identity; non-identity
    /// transformations require the GDAL/PROJ adapter in a later integration layer.
    pub fn validate_identity_only(&self) -> Result<(), SpatialError> {
        if self.source == self.target { return Ok(()); }
        Err(SpatialError::Crs(format!(
            "transformation {} -> {} requires an explicit GDAL/PROJ operation; no implicit reprojection is performed",
            self.source.identifier(), self.target.identifier()
        )))
    }
}

/// A parsed point feature from a GeoJSON FeatureCollection.
#[derive(Debug, Clone, PartialEq)]
pub struct PointFeature {
    /// Stable feature identifier; generated IDs are not inferred.
    pub id: String,
    /// WGS 84 location.
    pub point: GeoPoint,
    /// Original GeoJSON properties, retained without lossy coercion.
    pub properties: serde_json::Map<String, serde_json::Value>,
}

/// Parse a GeoJSON FeatureCollection of Point features with an explicit CRS declaration.
/// RFC 7946 GeoJSON coordinates are longitude, latitude in WGS 84. A non-4326
/// declaration is rejected rather than silently reinterpreted.
pub fn parse_geojson_points(input: &str, declared_crs: &Crs) -> Result<Vec<PointFeature>, SpatialError> {
    if declared_crs != &Crs::wgs84() {
        return Err(SpatialError::Crs(format!(
            "GeoJSON RFC 7946 coordinates must be EPSG:4326; received {}", declared_crs.identifier()
        )));
    }
    let geojson: GeoJson = input.parse::<GeoJson>().map_err(|e| SpatialError::GeoJson(e.to_string()))?;
    let collection = match geojson {
        GeoJson::FeatureCollection(fc) => fc,
        _ => return Err(SpatialError::GeoJson("expected a FeatureCollection".into())),
    };
    let mut seen = HashSet::new();
    let mut output = Vec::with_capacity(collection.features.len());
    for (index, feature) in collection.features.into_iter().enumerate() {
        let id = feature.id.map(|v| match v {
            geojson::feature::Id::String(s) => s,
            geojson::feature::Id::Number(n) => n.to_string(),
        }).ok_or_else(|| SpatialError::GeoJson(format!("feature at index {index} has no explicit id")))?;
        if !seen.insert(id.clone()) { return Err(SpatialError::DuplicateId(id)); }
        let geometry = feature.geometry.ok_or_else(|| SpatialError::GeoJson(format!("feature {id} has no geometry")))?;
        let coordinates = match geometry.value {
            Value::Point(c) if c.len() >= 2 => c,
            _ => return Err(SpatialError::GeoJson(format!("feature {id} must have Point geometry"))),
        };
        let point = GeoPoint::new(coordinates[1], coordinates[0])
            .map_err(|e| SpatialError::Coordinate(format!("feature {id}: {e}")))?;
        output.push(PointFeature { id, point, properties: feature.properties.unwrap_or_default() });
    }
    Ok(output)
}

/// Convert imported point features to domain assets using an explicit class mapping.
/// No class is inferred from property names or values.
pub fn bind_point_assets<F>(features: &[PointFeature], mut class_for: F) -> Result<Vec<Asset>, SpatialError>
where F: FnMut(&PointFeature) -> Option<crpa_domain::AssetClass> {
    features.iter().map(|feature| {
        let class = class_for(feature).ok_or_else(|| SpatialError::GeoJson(format!(
            "feature {} has no caller-supplied asset class mapping", feature.id
        )))?;
        let asset = Asset {
            id: feature.id.clone(), location: feature.point, class, replacement_value: None,
            structural_system: None, year_built: None, storeys: None,
            first_floor_elevation_m: None, vertical_datum: None,
        };
        asset.validate().map_err(|e| SpatialError::GeoJson(format!("feature {}: {e}", feature.id)))?;
        Ok(asset)
    }).collect()
}

#[derive(Debug, Clone, Copy)]
struct IndexedPoint { id: usize, x: f64, y: f64 }
impl RTreeObject for IndexedPoint {
    type Envelope = AABB<[f64; 2]>;
    fn envelope(&self) -> Self::Envelope { AABB::from_point([self.x, self.y]) }
}

/// Immutable point index in the coordinate units of its declared CRS.
/// Distance queries are planar and must only be used with an appropriate projected CRS.
pub struct PointIndex {
    crs: Crs,
    points: Vec<PointFeature>,
    tree: RTree<IndexedPoint>,
}
impl PointIndex {
    /// Build an index. Geographic degrees are allowed for bounding-box queries only.
    pub fn new(points: Vec<PointFeature>, crs: Crs) -> Result<Self, SpatialError> {
        if points.is_empty() { return Ok(Self { crs, points, tree: RTree::new() }); }
        let indexed = points.iter().enumerate().map(|(id, p)| IndexedPoint {
            id, x: p.point.longitude, y: p.point.latitude,
        }).collect::<Vec<_>>();
        Ok(Self { crs, points, tree: RTree::bulk_load(indexed) })
    }
    /// CRS used by this index.
    pub fn crs(&self) -> &Crs { &self.crs }
    /// Number of indexed points.
    pub fn len(&self) -> usize { self.points.len() }
    /// Whether the index contains no points.
    pub fn is_empty(&self) -> bool { self.points.is_empty() }
    /// Return feature IDs within an inclusive axis-aligned bounding box.
    pub fn within_bbox(&self, min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Vec<&PointFeature> {
        if [min_x, min_y, max_x, max_y].iter().any(|v| !v.is_finite()) || min_x > max_x || min_y > max_y {
            return Vec::new();
        }
        self.tree.locate_in_envelope_intersecting(&AABB::from_corners([min_x, min_y], [max_x, max_y]))
            .map(|p| &self.points[p.id]).collect()
    }
}

/// Raster cell result. NoData and outside-coverage are distinct states.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sample {
    /// Finite cell value with declared units.
    Value(f64),
    /// Cell is inside the raster but equals its NoData marker or mask.
    NoData,
    /// Coordinate maps outside the raster extent.
    OutsideCoverage,
}

/// In-memory north-up raster grid. Coordinates and values must share the declared CRS.
/// This deliberately supports axis-aligned grids only; rotated affine transforms must
/// be handled by a GDAL-backed reader rather than approximated.
pub struct RasterGrid {
    crs: Crs,
    width: usize,
    height: usize,
    origin_x: f64,
    origin_y: f64,
    pixel_width: f64,
    pixel_height: f64,
    nodata: Option<f64>,
    values: Vec<f64>,
}
impl RasterGrid {
    /// Construct a north-up grid from row-major values. Pixel height is normally negative.
    #[allow(clippy::too_many_arguments)]
    pub fn new(crs: Crs, width: usize, height: usize, origin_x: f64, origin_y: f64,
        pixel_width: f64, pixel_height: f64, nodata: Option<f64>, values: Vec<f64>)
        -> Result<Self, SpatialError> {
        if width == 0 || height == 0 || width.checked_mul(height) != Some(values.len()) {
            return Err(SpatialError::InvalidRaster("dimensions must be non-zero and match cell count".into()));
        }
        if [origin_x, origin_y, pixel_width, pixel_height].iter().any(|v| !v.is_finite())
            || pixel_width == 0.0 || pixel_height == 0.0 {
            return Err(SpatialError::InvalidRaster("geotransform values must be finite with non-zero pixel sizes".into()));
        }
        if nodata.is_some_and(|v| !v.is_finite()) {
            return Err(SpatialError::InvalidRaster("NoData marker must be finite".into()));
        }
        Ok(Self { crs, width, height, origin_x, origin_y, pixel_width, pixel_height, nodata, values })
    }
    /// Raster CRS.
    pub fn crs(&self) -> &Crs { &self.crs }
    /// Sample the containing pixel using its centre-based cell footprint.
    pub fn sample(&self, x: f64, y: f64) -> Sample {
        if !x.is_finite() || !y.is_finite() { return Sample::OutsideCoverage; }
        let col_f = (x - self.origin_x) / self.pixel_width;
        let row_f = (y - self.origin_y) / self.pixel_height;
        if col_f < 0.0 || row_f < 0.0 || col_f >= self.width as f64 || row_f >= self.height as f64 {
            return Sample::OutsideCoverage;
        }
        let col = col_f.floor() as usize;
        let row = row_f.floor() as usize;
        let value = self.values[row * self.width + col];
        if !value.is_finite() || self.nodata.is_some_and(|n| value == n) { Sample::NoData }
        else { Sample::Value(value) }
    }
}


/// A polygon feature parsed from RFC 7946 GeoJSON.
/// Coordinates are longitude/latitude pairs; the first ring is the exterior and
/// subsequent rings are interior holes. MultiPolygons retain each component.
#[derive(Debug, Clone, PartialEq)]
pub struct PolygonFeature {
    /// Stable feature identifier from the source GeoJSON.
    pub id: String,
    /// Polygon components; each component contains exterior then interior rings.
    pub polygons: Vec<Vec<Vec<[f64; 2]>>>,
    /// Original GeoJSON properties, retained without lossy coercion.
    pub properties: serde_json::Map<String, serde_json::Value>,
}

/// One point-to-polygon spatial relation. A point may be assigned to multiple
/// polygons when source polygons overlap or share a boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PointPolygonAssignment {
    /// Point feature identifier.
    pub point_id: String,
    /// Polygon feature identifier.
    pub polygon_id: String,
}

/// Parse a GeoJSON FeatureCollection containing Polygon or MultiPolygon features.
/// RFC 7946 coordinates are interpreted as WGS84 longitude/latitude; non-4326
/// declarations, missing IDs, duplicate IDs, invalid rings, and other geometry
/// types are rejected.
pub fn parse_geojson_polygons(
    input: &str,
    declared_crs: &Crs,
) -> Result<Vec<PolygonFeature>, SpatialError> {
    if declared_crs != &Crs::wgs84() {
        return Err(SpatialError::Crs(format!(
            "GeoJSON RFC 7946 coordinates must be EPSG:4326; received {}",
            declared_crs.identifier()
        )));
    }
    let geojson: GeoJson = input.parse::<GeoJson>()
        .map_err(|e| SpatialError::GeoJson(e.to_string()))?;
    let collection = match geojson {
        GeoJson::FeatureCollection(fc) => fc,
        _ => return Err(SpatialError::GeoJson("expected a FeatureCollection".into())),
    };
    let mut seen = HashSet::new();
    let mut output = Vec::with_capacity(collection.features.len());
    for (index, feature) in collection.features.into_iter().enumerate() {
        let id = feature.id.map(|v| match v {
            geojson::feature::Id::String(s) => s,
            geojson::feature::Id::Number(n) => n.to_string(),
        }).ok_or_else(|| SpatialError::GeoJson(format!(
            "feature at index {index} has no explicit id"
        )))?;
        if !seen.insert(id.clone()) { return Err(SpatialError::DuplicateId(id)); }
        let geometry = feature.geometry.ok_or_else(|| SpatialError::GeoJson(format!(
            "feature {id} has no geometry"
        )))?;
        let polygons = match geometry.value {
            Value::Polygon(rings) => vec![rings],
            Value::MultiPolygon(polygons) => polygons,
            _ => return Err(SpatialError::GeoJson(format!(
                "feature {id} must have Polygon or MultiPolygon geometry"
            ))),
        };
        if polygons.is_empty() {
            return Err(SpatialError::GeoJson(format!("feature {id} has empty polygon geometry")));
        }
        let mut validated = Vec::with_capacity(polygons.len());
        for (polygon_index, rings) in polygons.into_iter().enumerate() {
            if rings.is_empty() {
                return Err(SpatialError::GeoJson(format!(
                    "feature {id} polygon {polygon_index} has no exterior ring"
                )));
            }
            let mut validated_rings = Vec::with_capacity(rings.len());
            for (ring_index, ring) in rings.into_iter().enumerate() {
                if ring.len() < 4 || ring.first() != ring.last() {
                    return Err(SpatialError::GeoJson(format!(
                        "feature {id} polygon {polygon_index} ring {ring_index} must be closed and contain at least four positions"
                    )));
                }
                let mut positions = Vec::with_capacity(ring.len());
                for coordinate in ring {
                    if coordinate.len() < 2
                        || !coordinate[0].is_finite()
                        || !coordinate[1].is_finite()
                        || !(-180.0..=180.0).contains(&coordinate[0])
                        || !(-90.0..=90.0).contains(&coordinate[1])
                    {
                        return Err(SpatialError::Coordinate(format!(
                            "feature {id} polygon {polygon_index} ring {ring_index} contains an invalid WGS84 position"
                        )));
                    }
                    positions.push([coordinate[0], coordinate[1]]);
                }
                validated_rings.push(positions);
            }
            validated.push(validated_rings);
        }
        output.push(PolygonFeature {
            id,
            polygons: validated,
            properties: feature.properties.unwrap_or_default(),
        });
    }
    Ok(output)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RingLocation { Outside, Inside, Boundary }

/// Point-in-ring test with an inclusive boundary tolerance in coordinate units.
/// The tolerance is deliberately small and documented; this is a planar lon/lat
/// overlay, not a geodesic topology engine.
fn locate_in_ring(point: [f64; 2], ring: &[[f64; 2]]) -> RingLocation {
    const EPS: f64 = 1.0e-12;
    let mut inside = false;
    for index in 0..ring.len() - 1 {
        let a = ring[index];
        let b = ring[index + 1];
        let cross = (point[1] - a[1]) * (b[0] - a[0])
            - (point[0] - a[0]) * (b[1] - a[1]);
        let dot = (point[0] - a[0]) * (b[0] - a[0])
            + (point[1] - a[1]) * (b[1] - a[1]);
        let length_sq = (b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2);
        if cross.abs() <= EPS && dot >= -EPS && dot <= length_sq + EPS {
            return RingLocation::Boundary;
        }
        let intersects = (a[1] > point[1]) != (b[1] > point[1])
            && point[0] < (b[0] - a[0]) * (point[1] - a[1])
                / (b[1] - a[1]) + a[0];
        if intersects { inside = !inside; }
    }
    if inside { RingLocation::Inside } else { RingLocation::Outside }
}

fn point_in_polygon_component(point: [f64; 2], rings: &[Vec<[f64; 2]>]) -> bool {
    let Some(exterior) = rings.first() else { return false; };
    if locate_in_ring(point, exterior) == RingLocation::Outside { return false; }
    for hole in rings.iter().skip(1) {
        match locate_in_ring(point, hole) {
            RingLocation::Inside => return false,
            // The hole boundary is also a boundary of the polygon surface.
            RingLocation::Boundary | RingLocation::Outside => {}
        }
    }
    true
}

/// Assign WGS84 point features to all containing polygon features.
/// Results preserve point order and polygon order, making the output deterministic.
/// Exterior and hole boundaries are inclusive; points strictly inside a hole are
/// excluded. Overlapping polygons intentionally produce multiple assignments.
/// This is a planar longitude/latitude overlay suitable for local/regional datasets;
/// use a projected, topology-aware workflow for large-area or antimeridian-crossing data.
pub fn overlay_points_on_polygons(
    points: &[PointFeature],
    polygons: &[PolygonFeature],
) -> Vec<PointPolygonAssignment> {
    let mut assignments = Vec::new();
    for point in points {
        let coordinate = [point.point.longitude, point.point.latitude];
        for polygon in polygons {
            if polygon.polygons.iter().any(|component| {
                point_in_polygon_component(coordinate, component)
            }) {
                assignments.push(PointPolygonAssignment {
                    point_id: point.id.clone(),
                    polygon_id: polygon.id.clone(),
                });
            }
        }
    }
    assignments
}

#[cfg(test)]
mod tests {
    use super::*;
    fn feature(id: &str, lon: f64, lat: f64) -> PointFeature {
        PointFeature { id: id.into(), point: GeoPoint::new(lat, lon).unwrap(), properties: serde_json::Map::new() }
    }

    #[test]
    fn parses_polygon_and_assigns_points_with_hole_semantics() {
        let json = r#"{"type":"FeatureCollection","features":[
          {"type":"Feature","id":"zone-1","properties":{"name":"Zone 1"},"geometry":{"type":"Polygon","coordinates":[
            [[72.0,33.0],[74.0,33.0],[74.0,35.0],[72.0,35.0],[72.0,33.0]],
            [[72.5,33.5],[73.5,33.5],[73.5,34.5],[72.5,34.5],[72.5,33.5]]
          ]}},
          {"type":"Feature","id":"zone-2","properties":{},"geometry":{"type":"MultiPolygon","coordinates":[
            [[[73.0,33.0],[75.0,33.0],[75.0,35.0],[73.0,35.0],[73.0,33.0]]]
          ]}}
        ]}"#;
        let polygons = parse_geojson_polygons(json, &Crs::wgs84()).unwrap();
        let points = vec![
            feature("inside", 72.25, 34.0),
            feature("hole", 73.0, 34.0),
            feature("edge", 72.0, 34.0),
            feature("overlap", 73.75, 34.75),
        ];
        let joined = overlay_points_on_polygons(&points, &polygons);
        assert_eq!(joined, vec![
            PointPolygonAssignment { point_id:"inside".into(), polygon_id:"zone-1".into() },
            // The point is excluded from zone-1's hole but remains inside zone-2.
            PointPolygonAssignment { point_id:"hole".into(), polygon_id:"zone-2".into() },
            PointPolygonAssignment { point_id:"edge".into(), polygon_id:"zone-1".into() },
            PointPolygonAssignment { point_id:"overlap".into(), polygon_id:"zone-1".into() },
            PointPolygonAssignment { point_id:"overlap".into(), polygon_id:"zone-2".into() },
        ]);
    }

    #[test]
    fn polygon_parser_rejects_open_rings_and_duplicate_ids() {
        let open = r#"{"type":"FeatureCollection","features":[{"type":"Feature","id":"x","properties":{},"geometry":{"type":"Polygon","coordinates":[[[0,0],[1,0],[1,1],[0,1]]]}}]}"#;
        assert!(parse_geojson_polygons(open, &Crs::wgs84()).is_err());
        let duplicate = r#"{"type":"FeatureCollection","features":[
          {"type":"Feature","id":"x","properties":{},"geometry":{"type":"Polygon","coordinates":[[[0,0],[1,0],[1,1],[0,1],[0,0]]]}},
          {"type":"Feature","id":"x","properties":{},"geometry":{"type":"Polygon","coordinates":[[[2,2],[3,2],[3,3],[2,3],[2,2]]]}}
        ]}"#;
        assert!(matches!(parse_geojson_polygons(duplicate, &Crs::wgs84()), Err(SpatialError::DuplicateId(_))));
    }

    #[test]
    fn rejects_non_4326_geojson_crs() {
        assert!(parse_geojson_points("{\"type\":\"FeatureCollection\",\"features\":[]}", &Crs { authority:"EPSG".into(), code:3857, axis_contract:"metres".into() }).is_err());
    }
    #[test]
    fn parses_geojson_point_with_explicit_id() {
        let json = r#"{"type":"FeatureCollection","features":[{"type":"Feature","id":"P-1","properties":{"kind":"building"},"geometry":{"type":"Point","coordinates":[73.0,33.7]}}]}"#;
        let parsed = parse_geojson_points(json, &Crs::wgs84()).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].point.longitude, 73.0);
        assert_eq!(parsed[0].point.latitude, 33.7);
    }
    #[test]
    fn rejects_missing_ids_and_duplicate_ids() {
        let missing = r#"{"type":"FeatureCollection","features":[{"type":"Feature","properties":{},"geometry":{"type":"Point","coordinates":[73,33]}}]}"#;
        assert!(parse_geojson_points(missing, &Crs::wgs84()).is_err());
        let duplicate = r#"{"type":"FeatureCollection","features":[{"type":"Feature","id":"x","properties":{},"geometry":{"type":"Point","coordinates":[73,33]}},{"type":"Feature","id":"x","properties":{},"geometry":{"type":"Point","coordinates":[74,34]}}]}"#;
        assert!(matches!(parse_geojson_points(duplicate, &Crs::wgs84()), Err(SpatialError::DuplicateId(_))));
    }
    #[test]
    fn point_index_bbox_is_inclusive() {
        let index = PointIndex::new(vec![feature("a",73.0,33.0), feature("b",74.0,34.0)], Crs::wgs84()).unwrap();
        assert_eq!(index.within_bbox(73.0,33.0,73.0,33.0).len(), 1);
    }
    #[test]
    fn raster_sampling_distinguishes_nodata_and_outside() {
        let raster = RasterGrid::new(Crs::wgs84(), 2, 2, 0.0, 2.0, 1.0, -1.0, Some(-9999.0),
            vec![1.0, -9999.0, f64::NAN, 4.0]).unwrap();
        assert_eq!(raster.sample(0.5,1.5), Sample::Value(1.0));
        assert_eq!(raster.sample(1.5,1.5), Sample::NoData);
        assert_eq!(raster.sample(0.5,0.5), Sample::NoData);
        assert_eq!(raster.sample(3.0,1.0), Sample::OutsideCoverage);
    }
    #[test]
    fn rejects_raster_shape_mismatch() {
        assert!(RasterGrid::new(Crs::wgs84(),2,2,0.0,2.0,1.0,-1.0,None,vec![1.0]).is_err());
    }
    #[test]
    fn refuses_implicit_crs_conversion() {
        let spec = TransformSpec { source: Crs::wgs84(), target: Crs { authority:"EPSG".into(), code:32643, axis_contract:"easting,northing; metres".into() }, operation:None };
        assert!(spec.validate_identity_only().is_err());
    }
}
