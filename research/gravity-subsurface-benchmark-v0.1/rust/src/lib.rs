//! Raw-preserving parser for NOAA Africa gravity station rows.
//! Does not resolve CRS/sign conflicts or apply gravity reductions.

#[derive(Debug, Clone, PartialEq)]
pub struct RawGravityStation {
    pub source_line_number: usize,
    pub latitude_deg_raw: f64,
    pub longitude_deg_raw: f64,
    pub vertical_ordinate_raw_m: f64,
    pub observed_gravity_raw_mgal: f64,
    /// Exact 40-column ASCII record, excluding the line terminator.
    pub raw_record_ascii: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    NonAscii,
    TooShort { actual: usize },
    UnexpectedTrailingData { actual: usize },
    UnexpectedSeparatorData,
    InvalidNumber { field: &'static str },
    NonFinite { field: &'static str },
    LatitudeOutOfRange,
    LongitudeOutOfRange,
}

fn parse_field(bytes: &[u8], field: &'static str) -> Result<f64, ParseError> {
    let text = std::str::from_utf8(bytes)
        .map_err(|_| ParseError::NonAscii)?
        .trim();
    let value = text
        .parse::<f64>()
        .map_err(|_| ParseError::InvalidNumber { field })?;
    if !value.is_finite() {
        return Err(ParseError::NonFinite { field });
    }
    Ok(value)
}

/// Parse 1-based inclusive columns from africa.fmt:
/// latitude 1-9, longitude 11-19, vertical ordinate 20-29, gravity 32-40.
pub fn parse_record(
    line: &str,
    source_line_number: usize,
) -> Result<RawGravityStation, ParseError> {
    let row = line.trim_end_matches(['\r', '\n']);
    if !row.is_ascii() {
        return Err(ParseError::NonAscii);
    }
    let b = row.as_bytes();
    if b.len() < 40 {
        return Err(ParseError::TooShort { actual: b.len() });
    }
    if b.len() > 40 {
        return Err(ParseError::UnexpectedTrailingData { actual: b.len() });
    }
    if !b[9].is_ascii_whitespace() || b[29..31].iter().any(|x| !x.is_ascii_whitespace()) {
        return Err(ParseError::UnexpectedSeparatorData);
    }
    let lat = parse_field(&b[0..9], "latitude")?;
    let lon = parse_field(&b[10..19], "longitude")?;
    let vertical = parse_field(&b[19..29], "vertical ordinate")?;
    let gravity = parse_field(&b[31..40], "observed gravity")?;
    if !(-90.0..=90.0).contains(&lat) {
        return Err(ParseError::LatitudeOutOfRange);
    }
    if !(-180.0..=180.0).contains(&lon) {
        return Err(ParseError::LongitudeOutOfRange);
    }
    Ok(RawGravityStation {
        source_line_number,
        latitude_deg_raw: lat,
        longitude_deg_raw: lon,
        vertical_ordinate_raw_m: vertical,
        observed_gravity_raw_mgal: gravity,
        raw_record_ascii: row.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    const ROW: &str = "-34.39150  17.71900   -589.00  979724.79";

    #[test]
    fn parses_columns() {
        let r = parse_record(ROW, 1).unwrap();
        assert!((r.latitude_deg_raw + 34.39150).abs() < 1e-12);
        assert!((r.longitude_deg_raw - 17.71900).abs() < 1e-12);
        assert_eq!(r.vertical_ordinate_raw_m, -589.0);
        assert!((r.observed_gravity_raw_mgal - 979724.79).abs() < 1e-12);
    }

    #[test]
    fn preserves_negative_vertical_value() {
        assert_eq!(
            parse_record(ROW, 1).unwrap().vertical_ordinate_raw_m,
            -589.0
        );
    }

    #[test]
    fn rejects_short_row() {
        assert!(matches!(
            parse_record("-34.39150 17.71900", 2),
            Err(ParseError::TooShort { .. })
        ));
    }

    #[test]
    fn rejects_non_ascii() {
        assert_eq!(
            parse_record(&format!("{ROW}é"), 3),
            Err(ParseError::NonAscii)
        );
    }

    #[test]
    fn rejects_nan() {
        let row = format!("{:>9}{}", "NaN", &ROW[9..]);
        assert!(matches!(
            parse_record(&row, 4),
            Err(ParseError::NonFinite { .. })
        ));
    }

    #[test]
    fn rejects_latitude_out_of_range() {
        let row = format!("+91.00000{}", &ROW[9..]);
        assert_eq!(parse_record(&row, 5), Err(ParseError::LatitudeOutOfRange));
    }

    #[test]
    fn rejects_longitude_out_of_range() {
        let row = format!("{}{}{}", &ROW[..10], " 181.0000", &ROW[19..]);
        assert_eq!(parse_record(&row, 6), Err(ParseError::LongitudeOutOfRange));
    }

    #[test]
    fn retains_line_number() {
        assert_eq!(parse_record(ROW, 42).unwrap().source_line_number, 42);
    }

    #[test]
    fn rejects_trailing_columns() {
        let row = format!("{ROW}X");
        assert!(matches!(
            parse_record(&row, 9),
            Err(ParseError::UnexpectedTrailingData { actual: 41 })
        ));
    }

    #[test]
    fn preserves_raw_record_exactly() {
        let row = parse_record(ROW, 10).unwrap();
        assert_eq!(row.raw_record_ascii, ROW);
    }
}

pub mod resolution;

pub mod prism;
