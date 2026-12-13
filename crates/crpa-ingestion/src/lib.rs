//! Auditable CSV portfolio ingestion. Spatial input CRS is explicit; no implicit reprojection occurs.
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Read;
use crpa_domain::{Asset, AssetClass, DomainError, GeoPoint, Money};

/// Coordinate reference system accepted by this ingestion boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoordinateSystem {
    /// EPSG:4326 longitude/latitude in decimal degrees (WGS 84).
    Epsg4326,
}

/// Import configuration. The source CRS must be declared by the caller.
#[derive(Debug, Clone, Copy)]
pub struct ImportOptions {
    /// Declared coordinate reference system of latitude/longitude columns.
    pub source_crs: CoordinateSystem,
    /// CSV delimiter; defaults to comma.
    pub delimiter: u8,
}
impl ImportOptions {
    /// Construct options for a source explicitly declared as WGS 84 / EPSG:4326.
    pub const fn wgs84() -> Self {
        Self { source_crs: CoordinateSystem::Epsg4326, delimiter: b',' }
    }
}

/// One accepted asset and its original input attributes.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportedAsset {
    /// Normalized typed domain asset.
    pub asset: Asset,
    /// Original values keyed by normalized CSV header.
    pub source_attributes: BTreeMap<String, String>,
}

/// A row-level rejection. Row numbers are one-based and include the header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowIssue {
    /// CSV row number.
    pub row: usize,
    /// Field associated with the issue, if known.
    pub field: Option<String>,
    /// Human-readable explanation.
    pub message: String,
}

/// Auditable result of a portfolio import.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportReport {
    /// CRS declared by the caller.
    pub source_crs: CoordinateSystem,
    /// Number of data records encountered.
    pub rows_read: usize,
    /// Successfully parsed and validated assets.
    pub accepted: Vec<ImportedAsset>,
    /// Rejected rows; values are never silently coerced.
    pub rejected: Vec<RowIssue>,
    /// Non-fatal import observations.
    pub warnings: Vec<String>,
}
impl ImportReport {
    /// Fraction of input rows accepted; None for an empty input.
    pub fn acceptance_rate(&self) -> Option<f64> {
        (self.rows_read > 0).then(|| self.accepted.len() as f64 / self.rows_read as f64)
    }
}

/// Fatal errors that prevent row-level processing.
#[derive(Debug)]
pub enum ImportError {
    /// CSV parser or I/O failure.
    Csv(csv::Error),
    /// Required header is absent.
    MissingRequiredHeader(String),
    /// Header occurs more than once after normalization.
    DuplicateHeader(String),
    /// Delimiter is not a valid single-byte CSV delimiter.
    InvalidDelimiter,
}
impl std::fmt::Display for ImportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Csv(error) => write!(f, "CSV read error: {error}"),
            Self::MissingRequiredHeader(name) => write!(f, "missing required column: {name}"),
            Self::DuplicateHeader(name) => write!(f, "duplicate column after normalization: {name}"),
            Self::InvalidDelimiter => write!(f, "invalid CSV delimiter"),
        }
    }
}
impl std::error::Error for ImportError {}
impl From<csv::Error> for ImportError {
    fn from(value: csv::Error) -> Self { Self::Csv(value) }
}

/// Read a portfolio CSV. Required headers: asset_id, latitude, longitude, asset_class.
///
/// Optional headers: replacement_value, currency, structural_system, year_built,
/// storeys, first_floor_elevation_m, and vertical_datum. Unknown columns are retained
/// in source_attributes. Missing optional values remain None; malformed supplied
/// values reject that row. Coordinates use the declared CRS.
pub fn import_portfolio<R: Read>(input: R, options: ImportOptions) -> Result<ImportReport, ImportError> {
    if matches!(options.delimiter, b'\n' | b'\r' | b'"') { return Err(ImportError::InvalidDelimiter); }

    let mut reader = csv::ReaderBuilder::new()
        .delimiter(options.delimiter)
        .trim(csv::Trim::All)
        .flexible(false)
        .from_reader(input);
    let raw_headers = reader.headers()?.clone();
    let mut headers = HashMap::new();
    for (index, raw) in raw_headers.iter().enumerate() {
        let name = raw.trim().to_ascii_lowercase();
        if name.is_empty() { continue; }
        if headers.insert(name.clone(), index).is_some() { return Err(ImportError::DuplicateHeader(name)); }
    }
    for required in ["asset_id", "latitude", "longitude", "asset_class"] {
        if !headers.contains_key(required) { return Err(ImportError::MissingRequiredHeader(required.to_owned())); }
    }

    let known: HashSet<&str> = [
        "asset_id", "latitude", "longitude", "asset_class", "replacement_value",
        "currency", "structural_system", "year_built", "storeys",
        "first_floor_elevation_m", "vertical_datum",
    ].into_iter().collect();
    let unknown: Vec<_> = headers.keys().filter(|name| !known.contains(name.as_str())).cloned().collect();
    let warnings = if unknown.is_empty() { Vec::new() } else {
        vec![format!("Unmapped columns retained as source attributes: {}", unknown.join(", "))]
    };

    let mut report = ImportReport { source_crs: options.source_crs, rows_read: 0, accepted: Vec::new(), rejected: Vec::new(), warnings };
    let mut seen_ids = HashSet::new();
    for (record_index, result) in reader.records().enumerate() {
        let record = result?;
        report.rows_read += 1;
        let row_number = record_index + 2;
        match parse_record(&record, &raw_headers, &headers, row_number) {
            Ok(imported) => {
                if !seen_ids.insert(imported.asset.id.clone()) {
                    report.rejected.push(RowIssue {
                        row: row_number, field: Some("asset_id".into()),
                        message: format!("duplicate asset_id '{}'; first valid occurrence retained", imported.asset.id),
                    });
                } else { report.accepted.push(imported); }
            }
            Err(issue) => report.rejected.push(issue),
        }
    }
    Ok(report)
}

fn value<'a>(record: &'a csv::StringRecord, headers: &HashMap<String, usize>, name: &str) -> &'a str {
    headers.get(name).and_then(|index| record.get(*index)).unwrap_or("").trim()
}
fn required_text(record: &csv::StringRecord, headers: &HashMap<String, usize>, row: usize, field: &str) -> Result<String, RowIssue> {
    let text = value(record, headers, field);
    if text.is_empty() { return Err(issue(row, field, "value is required")); }
    Ok(text.to_owned())
}
fn optional_number<T: std::str::FromStr>(record: &csv::StringRecord, headers: &HashMap<String, usize>, row: usize, field: &str) -> Result<Option<T>, RowIssue> {
    let raw = value(record, headers, field);
    if raw.is_empty() { return Ok(None); }
    raw.parse::<T>().map(Some).map_err(|_| issue(row, field, format!("invalid numeric value '{raw}'")))
}
fn optional_string(record: &csv::StringRecord, headers: &HashMap<String, usize>, field: &str) -> Option<String> {
    let raw = value(record, headers, field);
    (!raw.is_empty()).then(|| raw.to_owned())
}
fn parse_record(record: &csv::StringRecord, raw_headers: &csv::StringRecord, headers: &HashMap<String, usize>, row: usize) -> Result<ImportedAsset, RowIssue> {
    let id = required_text(record, headers, row, "asset_id")?;
    let latitude: f64 = required_text(record, headers, row, "latitude")?.parse().map_err(|_| issue(row, "latitude", "expected decimal degrees"))?;
    let longitude: f64 = required_text(record, headers, row, "longitude")?.parse().map_err(|_| issue(row, "longitude", "expected decimal degrees"))?;
    let location = GeoPoint::new(latitude, longitude).map_err(|e| domain_issue(row, "latitude/longitude", e))?;
    let class_text = required_text(record, headers, row, "asset_class")?;
    let class = parse_asset_class(&class_text).ok_or_else(|| issue(row, "asset_class", format!("unsupported class '{class_text}'")))?;

    let raw_value: Option<f64> = optional_number(record, headers, row, "replacement_value")?;
    let currency_text = value(record, headers, "currency");
    let replacement_value = match (raw_value, currency_text.is_empty()) {
        (None, true) => None,
        (Some(_), true) => return Err(issue(row, "currency", "currency is required when replacement_value is supplied")),
        (None, false) => return Err(issue(row, "replacement_value", "replacement_value is required when currency is supplied")),
        (Some(amount), false) => {
            let chars: Vec<char> = currency_text.chars().collect();
            if chars.len() != 3 { return Err(issue(row, "currency", "expected a three-letter uppercase ISO 4217 code")); }
            Some(Money::new(amount, [chars[0], chars[1], chars[2]]).map_err(|e| domain_issue(row, "replacement_value/currency", e))?)
        }
    };
    let asset = Asset {
        id, location, class, replacement_value,
        structural_system: optional_string(record, headers, "structural_system"),
        year_built: optional_number(record, headers, row, "year_built")?,
        storeys: optional_number(record, headers, row, "storeys")?,
        first_floor_elevation_m: optional_number(record, headers, row, "first_floor_elevation_m")?,
        vertical_datum: optional_string(record, headers, "vertical_datum"),
    };
    asset.validate().map_err(|e| domain_issue(row, "asset", e))?;
    let source_attributes = raw_headers.iter().enumerate().filter_map(|(index, header)| {
        let key = header.trim().to_ascii_lowercase();
        if key.is_empty() { return None; }
        record.get(index).map(|raw| (key, raw.to_owned()))
    }).collect();
    Ok(ImportedAsset { asset, source_attributes })
}
fn parse_asset_class(raw: &str) -> Option<AssetClass> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "residential" => Some(AssetClass::Residential),
        "commercial" => Some(AssetClass::Commercial),
        "industrial" => Some(AssetClass::Industrial),
        "transport_infrastructure" => Some(AssetClass::TransportInfrastructure),
        "utility_infrastructure" => Some(AssetClass::UtilityInfrastructure),
        "other" => Some(AssetClass::Other),
        _ => None,
    }
}
fn issue(row: usize, field: &str, message: impl Into<String>) -> RowIssue {
    RowIssue { row, field: Some(field.to_owned()), message: message.into() }
}
fn domain_issue(row: usize, field: &str, error: DomainError) -> RowIssue { issue(row, field, error.to_string()) }

#[cfg(test)]
mod tests {
    use super::*;
    const HEADER: &str = "asset_id,latitude,longitude,asset_class,replacement_value,currency,structural_system,year_built,storeys,first_floor_elevation_m,vertical_datum,local_code\n";

    #[test]
    fn imports_valid_asset_and_preserves_extra_fields() {
        let csv = format!("{HEADER}B-01,33.7,73.0,residential,12500000,PKR,reinforced_concrete,2018,3,450.2,EGM96,UC-7\n");
        let report = import_portfolio(csv.as_bytes(), ImportOptions::wgs84()).unwrap();
        assert_eq!(report.accepted.len(), 1);
        assert!(report.rejected.is_empty());
        assert_eq!(report.accepted[0].asset.id, "B-01");
        assert_eq!(report.accepted[0].source_attributes["local_code"], "UC-7");
        assert_eq!(report.source_crs, CoordinateSystem::Epsg4326);
    }
    #[test]
    fn rejects_invalid_coordinates_without_coercion() {
        let csv = format!("{HEADER}B-01,93,73,residential,,,,,,,,\n");
        let report = import_portfolio(csv.as_bytes(), ImportOptions::wgs84()).unwrap();
        assert!(report.accepted.is_empty());
        assert_eq!(report.rejected[0].row, 2);
    }
    #[test]
    fn rejects_duplicate_ids_and_keeps_first_valid_row() {
        let csv = format!("{HEADER}B-01,33.7,73.0,residential,,,,,,,,\nB-01,33.8,73.1,commercial,,,,,,,,\n");
        let report = import_portfolio(csv.as_bytes(), ImportOptions::wgs84()).unwrap();
        assert_eq!(report.accepted.len(), 1);
        assert_eq!(report.rejected.len(), 1);
        assert_eq!(report.rejected[0].field.as_deref(), Some("asset_id"));
    }
    #[test]
    fn missing_optional_values_remain_missing() {
        let csv = format!("{HEADER}B-01,33.7,73.0,residential,,,,,,,,\n");
        let report = import_portfolio(csv.as_bytes(), ImportOptions::wgs84()).unwrap();
        assert!(report.accepted[0].asset.replacement_value.is_none());
        assert!(report.accepted[0].asset.structural_system.is_none());
    }
    #[test]
    fn replacement_value_requires_currency() {
        let csv = format!("{HEADER}B-01,33.7,73.0,residential,5000,,,,,,,\n");
        let report = import_portfolio(csv.as_bytes(), ImportOptions::wgs84()).unwrap();
        assert_eq!(report.rejected[0].field.as_deref(), Some("currency"));
    }
    #[test]
    fn requires_explicit_minimum_schema() {
        let error = import_portfolio(&b"asset_id,latitude,longitude\n"[..], ImportOptions::wgs84()).unwrap_err();
        assert!(matches!(error, ImportError::MissingRequiredHeader(_)));
    }
    #[test]
    fn reports_acceptance_rate() {
        let csv = format!("{HEADER}B-01,33.7,73.0,residential,,,,,,,,\nB-02,95,73.0,residential,,,,,,,,\n");
        let report = import_portfolio(csv.as_bytes(), ImportOptions::wgs84()).unwrap();
        assert_eq!(report.acceptance_rate(), Some(0.5));
    }
}
