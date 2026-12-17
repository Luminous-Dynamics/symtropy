use super::sha256_hex;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const DATASET_AUDIT_SCHEMA_VERSION: &str = "truck-loading-source-audit-v0.1";
pub const EXPECTED_INSTANCE_COUNT_PER_CLASS: u32 = 150;
pub const MAX_INSTANCE_BYTES: u64 = 1_048_576;
pub const UPSTREAM_REPOSITORY: &str = "https://github.com/ivangipa/real_truck_loading_instances";

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Section {
    Truck,
    Pallet,
    Product,
}

impl Section {
    fn label(self) -> &'static str {
        match self {
            Self::Truck => "truck",
            Self::Pallet => "pallet",
            Self::Product => "product",
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct SectionAudit {
    pub marker_count: Option<u64>,
    pub observed_record_count: u64,
    pub field_width_histogram: BTreeMap<String, u64>,
    pub field_widths_consistent: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct InstanceAudit {
    pub class: String,
    pub instance_id: u32,
    pub relative_path: String,
    pub byte_count: u64,
    /// SHA-256 of the exact local downloaded bytes.
    pub raw_sha256: String,
    pub truck: SectionAudit,
    pub pallet: SectionAudit,
    pub product: SectionAudit,
    pub errors: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ClassAudit {
    pub expected_instance_count: u32,
    pub observed_instance_count: u64,
    pub missing_instance_ids: Vec<u32>,
    pub unexpected_instance_ids: Vec<u32>,
    pub section_field_width_histograms: BTreeMap<String, BTreeMap<String, u64>>,
    pub instances: Vec<InstanceAudit>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DatasetAuditReport {
    pub schema_version: String,
    pub upstream_repository: String,
    pub upstream_commit: String,
    pub source_license_status: String,
    pub redistribution_authorized: bool,
    pub semantic_mapping_status: String,
    pub light: ClassAudit,
    pub heavy: ClassAudit,
    pub total_instance_count: u64,
    pub parse_error_count: u64,
    pub raw_source_files_embedded: bool,
    pub claim_ceiling: String,
}

#[derive(Default)]
struct SectionAccumulator {
    marker_count: Option<u64>,
    record_count: u64,
    widths: BTreeMap<String, u64>,
}

#[derive(Default)]
struct ParsedInstance {
    sections: BTreeMap<Section, SectionAccumulator>,
    errors: Vec<String>,
}

fn sha256_commit_is_valid(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Inspect one local instance without interpreting undocumented trailing fields.
///
/// The input parser recognizes section markers, checks numeric token syntax and records
/// the observed field-width histogram. It intentionally does not infer the meaning of
/// any column beyond the documented section structure.
fn parse_instance_bytes(
    class: &str,
    instance_id: u32,
    relative_path: String,
    bytes: &[u8],
) -> InstanceAudit {
    let mut parsed = ParsedInstance::default();
    if bytes.len() as u64 > MAX_INSTANCE_BYTES {
        parsed.errors.push(format!(
            "file exceeds {MAX_INSTANCE_BYTES} byte input limit"
        ));
    }

    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => {
            parsed.errors.push(format!("file is not valid UTF-8: {error}"));
            ""
        }
    };

    let mut current: Option<Section> = None;
    let mut marker_order = Vec::new();
    for (line_index, raw_line) in text.lines().enumerate() {
        let line_number = line_index + 1;
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.is_empty() {
            continue;
        }

        if tokens[0].starts_with('#') {
            let section = match tokens[0] {
                "#camion" => Section::Truck,
                "#pallet" => Section::Pallet,
                "#productos" => Section::Product,
                other => {
                    parsed.errors.push(format!(
                        "line {line_number}: unknown section marker {other}"
                    ));
                    current = None;
                    continue;
                }
            };
            if tokens.len() != 2 {
                parsed.errors.push(format!(
                    "line {line_number}: marker {} must have exactly one count token",
                    tokens[0]
                ));
                current = None;
                continue;
            }
            let count = match tokens[1].parse::<u64>() {
                Ok(count) => count,
                Err(_) => {
                    parsed.errors.push(format!(
                        "line {line_number}: marker count is not an unsigned integer"
                    ));
                    current = None;
                    continue;
                }
            };
            if parsed.sections.contains_key(&section) {
                parsed.errors.push(format!(
                    "line {line_number}: duplicate {} section",
                    section.label()
                ));
            } else {
                parsed.sections.insert(
                    section,
                    SectionAccumulator {
                        marker_count: Some(count),
                        ..SectionAccumulator::default()
                    },
                );
                marker_order.push(section);
            }
            current = Some(section);
            continue;
        }

        let section = match current {
            Some(section) => section,
            None => {
                parsed.errors.push(format!(
                    "line {line_number}: data record appears outside a recognized section"
                ));
                continue;
            }
        };

        for (token_index, token) in tokens.iter().enumerate() {
            match token.parse::<f64>() {
                Ok(number) if number.is_finite() => {}
                _ => parsed.errors.push(format!(
                    "line {line_number}: non-finite or non-numeric token at field {}",
                    token_index + 1
                )),
            }
        }

        if let Some(accumulator) = parsed.sections.get_mut(&section) {
            accumulator.record_count += 1;
            *accumulator
                .widths
                .entry(tokens.len().to_string())
                .or_insert(0) += 1;
        }
    }

    let expected_marker_order = [Section::Truck, Section::Pallet, Section::Product];
    if marker_order.as_slice() != expected_marker_order {
        parsed.errors.push(
            "section order must be exactly #camion, #pallet, #productos".to_string(),
        );
    }

    for section in expected_marker_order {
        let expected = match section {
            Section::Truck => 1,
            Section::Pallet => 4,
            Section::Product => parsed
                .sections
                .get(&Section::Product)
                .and_then(|value| value.marker_count)
                .unwrap_or(0),
        };
        match parsed.sections.get(&section) {
            Some(accumulator) => {
                if accumulator.record_count != expected {
                    parsed.errors.push(format!(
                        "{} section declares {expected} records but has {}",
                        section.label(),
                        accumulator.record_count
                    ));
                }
                if accumulator.widths.len() > 1 {
                    parsed.errors.push(format!(
                        "{} section contains inconsistent row widths",
                        section.label()
                    ));
                }
            }
            None => parsed.errors.push(format!(
                "missing {} section marker",
                section.label()
            )),
        }
    }

    let section_audit = |section: Section| -> SectionAudit {
        let accumulator = parsed.sections.get(&section);
        let widths = accumulator
            .map(|value| value.widths.clone())
            .unwrap_or_default();
        SectionAudit {
            marker_count: accumulator.and_then(|value| value.marker_count),
            observed_record_count: accumulator.map_or(0, |value| value.record_count),
            field_widths_consistent: widths.len() <= 1,
            field_width_histogram: widths,
        }
    };

    let raw_sha256 = sha256_hex(bytes);
    InstanceAudit {
        class: class.to_string(),
        instance_id,
        relative_path,
        byte_count: bytes.len() as u64,
        raw_sha256,
        truck: section_audit(Section::Truck),
        pallet: section_audit(Section::Pallet),
        product: section_audit(Section::Product),
        errors: parsed.errors,
    }
}

fn merge_histogram(
    target: &mut BTreeMap<String, u64>,
    source: &BTreeMap<String, u64>,
) {
    for (width, count) in source {
        *target.entry(width.clone()).or_insert(0) += count;
    }
}

fn audit_class(
    class: &str,
    directory: &Path,
) -> Result<ClassAudit, String> {
    let mut observed_ids = Vec::new();
    let entries = fs::read_dir(directory)
        .map_err(|error| format!("cannot read {} directory: {error}", class))?;
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot read directory entry: {error}"))?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if let Some(stem) = name
            .strip_prefix("inst3d_")
            .and_then(|value| value.strip_suffix(".csv"))
        {
            if let Ok(id) = stem.parse::<u32>() {
                observed_ids.push(id);
            }
        }
    }
    observed_ids.sort_unstable();

    let expected_ids: Vec<u32> = (0..EXPECTED_INSTANCE_COUNT_PER_CLASS).collect();
    let missing_instance_ids: Vec<u32> = expected_ids
        .iter()
        .copied()
        .filter(|id| !observed_ids.contains(id))
        .collect();
    let unexpected_instance_ids: Vec<u32> = observed_ids
        .iter()
        .copied()
        .filter(|id| *id >= EXPECTED_INSTANCE_COUNT_PER_CLASS)
        .collect();

    let mut instances = Vec::with_capacity(observed_ids.len());
    let mut histograms: BTreeMap<String, BTreeMap<String, u64>> = BTreeMap::new();
    for id in observed_ids.iter().copied() {
        let filename = format!("inst3d_{id}.csv");
        let path: PathBuf = directory.join(&filename);
        let metadata = fs::metadata(&path)
            .map_err(|error| format!("cannot inspect {class}/{filename}: {error}"))?;
        let mut audit = if metadata.len() > MAX_INSTANCE_BYTES {
            let bytes = fs::read(&path)
                .map_err(|error| format!("cannot read {class}/{filename}: {error}"))?;
            parse_instance_bytes(
                class,
                id,
                format!("{class}/{filename}"),
                &bytes,
            )
        } else {
            let bytes = fs::read(&path)
                .map_err(|error| format!("cannot read {class}/{filename}: {error}"))?;
            parse_instance_bytes(
                class,
                id,
                format!("{class}/{filename}"),
                &bytes,
            )
        };
        merge_histogram(
            histograms.entry("truck".to_string()).or_default(),
            &audit.truck.field_width_histogram,
        );
        merge_histogram(
            histograms.entry("pallet".to_string()).or_default(),
            &audit.pallet.field_width_histogram,
        );
        merge_histogram(
            histograms.entry("product".to_string()).or_default(),
            &audit.product.field_width_histogram,
        );
        instances.push(audit);
    }

    Ok(ClassAudit {
        expected_instance_count: EXPECTED_INSTANCE_COUNT_PER_CLASS,
        observed_instance_count: observed_ids.len() as u64,
        missing_instance_ids,
        unexpected_instance_ids,
        section_field_width_histograms: histograms,
        instances,
    })
}

/// Audit user-supplied local copies of both upstream folders. Raw data is not copied,
/// uploaded, transmitted, or embedded in the output report.
pub fn audit_external_truck_loading_dataset(
    light_dir: &Path,
    heavy_dir: &Path,
    upstream_commit: &str,
) -> Result<DatasetAuditReport, String> {
    if !sha256_commit_is_valid(upstream_commit) {
        return Err("upstream commit must be a 40-character hexadecimal Git commit id".to_string());
    }
    let light = audit_class("light", light_dir)?;
    let heavy = audit_class("heavy", heavy_dir)?;
    let parse_error_count = light
        .instances
        .iter()
        .chain(heavy.instances.iter())
        .map(|instance| instance.errors.len() as u64)
        .sum();
    let total_instance_count = light.observed_instance_count + heavy.observed_instance_count;

    Ok(DatasetAuditReport {
        schema_version: DATASET_AUDIT_SCHEMA_VERSION.to_string(),
        upstream_repository: UPSTREAM_REPOSITORY.to_string(),
        upstream_commit: upstream_commit.to_string(),
        source_license_status: "not_declared_in_upstream_github_metadata_as_checked_2026-12-17".to_string(),
        redistribution_authorized: false,
        semantic_mapping_status: "raw_section_and_row_width_audit_only_unmapped_columns".to_string(),
        light,
        heavy,
        total_instance_count,
        parse_error_count,
        raw_source_files_embedded: false,
        claim_ceiling: "Local source inventory, row structure, numeric token syntax and raw file SHA-256 only. No undocumented column semantics, pallet/box orientation, optimization, objective reproduction, vehicle feasibility, loading stability, securement or SOTA result is inferred.".to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "#camion 1
1 2572 16015 2743 20502.4 914 11176 10296.5 10205.8
#pallet 4
1 800 1200 144 25.0 1500
2 1000 1200 144 35.0 1245
3 800 600 144 9.5 750
4 1000 600 144 14.0 500
#productos 1
1 10258 116 267 356 1.80 0 0 1 1 0 0
";

    #[test]
    fn source_sample_preserves_unmapped_row_widths() {
        let report = parse_instance_bytes(
            "light",
            0,
            "light/inst3d_0.csv".to_string(),
            SAMPLE.as_bytes(),
        );
        assert!(report.errors.is_empty());
        assert_eq!(report.truck.field_width_histogram.get("9"), Some(&1));
        assert_eq!(report.pallet.field_width_histogram.get("6"), Some(&4));
        assert_eq!(report.product.field_width_histogram.get("12"), Some(&1));
        assert_eq!(report.raw_sha256.len(), 64);
    }

    #[test]
    fn mismatched_marker_count_is_rejected() {
        let invalid = SAMPLE.replace("#pallet 4", "#pallet 3");
        let report = parse_instance_bytes(
            "light",
            0,
            "light/inst3d_bad.csv".to_string(),
            invalid.as_bytes(),
        );
        assert!(report.errors.iter().any(|error| error.contains("declares 3 records but has 4")));
    }

    #[test]
    fn unknown_extra_fields_are_counted_not_interpreted() {
        let extended = SAMPLE.replace(
            "1 10258 116 267 356 1.80 0 0 1 1 0 0",
            "1 10258 116 267 356 1.80 0 0 1 1 0 0 77",
        );
        let report = parse_instance_bytes(
            "light",
            0,
            "light/inst3d_extended.csv".to_string(),
            extended.as_bytes(),
        );
        assert!(report.errors.iter().any(|error| error.contains("product section contains inconsistent row widths")));
    }

    #[test]
    fn unknown_markers_and_non_numeric_values_fail_closed() {
        let invalid = SAMPLE.replace("#productos 1", "#products 1");
        let report = parse_instance_bytes(
            "light",
            0,
            "light/inst3d_bad.csv".to_string(),
            invalid.as_bytes(),
        );
        assert!(!report.errors.is_empty());

        let invalid = SAMPLE.replace("1 10258 116 267 356 1.80", "1 10258 116 267 bad 1.80");
        let report = parse_instance_bytes(
            "light",
            0,
            "light/inst3d_bad.csv".to_string(),
            invalid.as_bytes(),
        );
        assert!(report.errors.iter().any(|error| error.contains("non-finite or non-numeric token")));
    }

    #[test]
    fn duplicate_or_missing_sections_fail_closed() {
        let invalid = SAMPLE.replace("#pallet 4", "#camion 1
1 1 1 1 1 1 1 1 1
#pallet 4");
        let report = parse_instance_bytes(
            "light",
            0,
            "light/inst3d_bad.csv".to_string(),
            invalid.as_bytes(),
        );
        assert!(report.errors.iter().any(|error| error.contains("duplicate truck section")));
    }
}
