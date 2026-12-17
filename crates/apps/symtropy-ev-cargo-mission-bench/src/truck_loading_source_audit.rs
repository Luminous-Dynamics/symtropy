use super::sha256_hex;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::Path;

pub const DATASET_AUDIT_SCHEMA_VERSION: &str = "truck-loading-source-audit-v0.1";
pub const EXPECTED_INSTANCE_COUNT_PER_CLASS: u32 = 150;
pub const MAX_INSTANCE_BYTES: u64 = 1_048_576;
pub const UPSTREAM_REPOSITORY: &str = "https://github.com/ivangipa/real_truck_loading_instances";
pub const PINNED_UPSTREAM_COMMIT: &str = "a90cae3e04b1d136d7e64bb0dc8b59c4923205c6";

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
    /// SHA-256 of the exact local downloaded bytes. Empty only when the size cap blocks reading.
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
    pub unrecognized_instance_filenames: Vec<String>,
    pub section_field_width_histograms: BTreeMap<String, BTreeMap<String, u64>>,
    pub instances: Vec<InstanceAudit>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DatasetAuditReport {
    pub schema_version: String,
    pub upstream_repository: String,
    pub upstream_commit: String,
    pub upstream_commit_attestation: String,
    pub source_license_status: String,
    pub redistribution_authorized: bool,
    pub semantic_mapping_status: String,
    pub inventory_complete: bool,
    pub structural_audit_clean: bool,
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

fn git_commit_is_valid(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn empty_section_audit() -> SectionAudit {
    SectionAudit {
        marker_count: None,
        observed_record_count: 0,
        field_width_histogram: BTreeMap::new(),
        field_widths_consistent: true,
    }
}

/// Inspect one local instance without interpreting undocumented trailing fields.
///
/// The parser recognizes section markers, checks numeric token syntax and records the
/// observed field-width histogram. It intentionally does not infer the meaning of
/// any column beyond the documented section structure.
fn parse_instance_bytes(
    class: &str,
    instance_id: u32,
    relative_path: String,
    bytes: &[u8],
) -> InstanceAudit {
    if bytes.len() as u64 > MAX_INSTANCE_BYTES {
        return oversized_instance_audit(
            class,
            instance_id,
            relative_path,
            bytes.len() as u64,
        );
    }
    let mut parsed = ParsedInstance::default();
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

    let truck = make_section_audit(&parsed, Section::Truck);
    let pallet = make_section_audit(&parsed, Section::Pallet);
    let product = make_section_audit(&parsed, Section::Product);
    let errors = parsed.errors;

    InstanceAudit {
        class: class.to_string(),
        instance_id,
        relative_path,
        byte_count: bytes.len() as u64,
        raw_sha256: sha256_hex(bytes),
        truck,
        pallet,
        product,
        errors,
    }
}

fn make_section_audit(parsed: &ParsedInstance, section: Section) -> SectionAudit {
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
}

fn oversized_instance_audit(
    class: &str,
    instance_id: u32,
    relative_path: String,
    byte_count: u64,
) -> InstanceAudit {
    let errors = vec![format!("file exceeds {MAX_INSTANCE_BYTES} byte input limit")];
    InstanceAudit {
        class: class.to_string(),
        instance_id,
        relative_path,
        byte_count,
        raw_sha256: String::new(),
        truck: empty_section_audit(),
        pallet: empty_section_audit(),
        product: empty_section_audit(),
        errors,
    }
}

fn merge_histogram(target: &mut BTreeMap<String, u64>, source: &BTreeMap<String, u64>) {
    for (width, count) in source {
        *target.entry(width.clone()).or_insert(0) += count;
    }
}

fn audit_class(class: &str, directory: &Path) -> Result<ClassAudit, String> {
    let entries =
        fs::read_dir(directory).map_err(|error| format!("cannot read {class} directory: {error}"))?;
    let mut file_map = BTreeMap::<u32, String>::new();
    let mut unrecognized_instance_filenames = Vec::new();

    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot read directory entry: {error}"))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if !(name.starts_with("inst3d_") && name.ends_with(".csv")) {
            continue;
        }
        let file_type = entry.file_type()
            .map_err(|error| format!("cannot inspect {class}/{name}: {error}"))?;
        if !file_type.is_file() {
            unrecognized_instance_filenames.push(format!("not a regular file: {name}"));
            continue;
        }
        let parsed_id = name
            .strip_prefix("inst3d_")
            .and_then(|value| value.strip_suffix(".csv"))
            .and_then(|value| value.parse::<u32>().ok());
        match parsed_id {
            Some(id) if name == format!("inst3d_{id}.csv") => {
                if file_map.insert(id, name.clone()).is_some() {
                    unrecognized_instance_filenames.push(format!("duplicate id alias: {name}"));
                }
            }
            _ => unrecognized_instance_filenames.push(name),
        }
    }
    unrecognized_instance_filenames.sort();

    let missing_instance_ids: Vec<u32> = (0..EXPECTED_INSTANCE_COUNT_PER_CLASS)
        .filter(|id| !file_map.contains_key(id))
        .collect();
    let unexpected_instance_ids: Vec<u32> = file_map
        .keys()
        .copied()
        .filter(|id| *id >= EXPECTED_INSTANCE_COUNT_PER_CLASS)
        .collect();

    let mut instances = Vec::with_capacity(file_map.len());
    let mut histograms: BTreeMap<String, BTreeMap<String, u64>> = BTreeMap::new();
    for (id, filename) in &file_map {
        let path = directory.join(filename);
        let relative_path = format!("{class}/{filename}");
        let file = fs::File::open(&path)
            .map_err(|error| format!("cannot open {class}/{filename}: {error}"))?;
        let mut bytes = Vec::new();
        file.take(MAX_INSTANCE_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| format!("cannot read {class}/{filename}: {error}"))?;
        let audit = parse_instance_bytes(class, *id, relative_path, &bytes);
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
        observed_instance_count: file_map.len() as u64,
        missing_instance_ids,
        unexpected_instance_ids,
        unrecognized_instance_filenames,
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
    if !git_commit_is_valid(upstream_commit) {
        return Err("upstream commit must be a 40-character hexadecimal Git commit id".to_string());
    }
    if upstream_commit != PINNED_UPSTREAM_COMMIT {
        return Err(format!(
            "v0.1 source audit is pinned to {PINNED_UPSTREAM_COMMIT}; use a new schema version for another upstream commit"
        ));
    }
    let light = audit_class("light", light_dir)?;
    let heavy = audit_class("heavy", heavy_dir)?;
    let parse_error_count: u64 = light
        .instances
        .iter()
        .chain(heavy.instances.iter())
        .map(|instance| instance.errors.len() as u64)
        .sum();
    let total_instance_count = light.observed_instance_count + heavy.observed_instance_count;
    let inventory_complete = light.observed_instance_count == EXPECTED_INSTANCE_COUNT_PER_CLASS as u64
        && heavy.observed_instance_count == EXPECTED_INSTANCE_COUNT_PER_CLASS as u64
        && light.missing_instance_ids.is_empty()
        && heavy.missing_instance_ids.is_empty()
        && light.unexpected_instance_ids.is_empty()
        && heavy.unexpected_instance_ids.is_empty()
        && light.unrecognized_instance_filenames.is_empty()
        && heavy.unrecognized_instance_filenames.is_empty();
    let structural_audit_clean = inventory_complete && parse_error_count == 0;

    Ok(DatasetAuditReport {
        schema_version: DATASET_AUDIT_SCHEMA_VERSION.to_string(),
        upstream_repository: UPSTREAM_REPOSITORY.to_string(),
        upstream_commit: upstream_commit.to_string(),
        upstream_commit_attestation: "caller_declaration_matches_pinned_v0_1_commit; tool does_not_verify_local_file_bytes_against_remote_git_blobs".to_string(),
        source_license_status: "not_declared_in_upstream_github_metadata_as_checked_2026-12-17".to_string(),
        redistribution_authorized: false,
        semantic_mapping_status: "raw_section_and_row_width_audit_only_unmapped_columns".to_string(),
        inventory_complete,
        structural_audit_clean,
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
    fn source_commit_is_pinned_for_v0_1() {
        assert!(audit_external_truck_loading_dataset(
            Path::new("/nonexistent/light"),
            Path::new("/nonexistent/heavy"),
            "0000000000000000000000000000000000000000"
        ).unwrap_err().contains("v0.1 source audit is pinned to"));
    }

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
        let invalid = SAMPLE.replace(
            "#pallet 4",
            "#camion 1\n1 1 1 1 1 1 1 1 1\n#pallet 4",
        );
        let report = parse_instance_bytes(
            "light",
            0,
            "light/inst3d_bad.csv".to_string(),
            invalid.as_bytes(),
        );
        assert!(report.errors.iter().any(|error| error.contains("duplicate truck section")));
    }

    #[test]
    fn local_audit_reports_incomplete_inventory_and_raw_sha_without_semantic_promotion() {
        let root = std::env::temp_dir().join(format!(
            "truck-loading-source-audit-{}",
            std::process::id()
        ));
        let light = root.join("light");
        let heavy = root.join("heavy");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&light).unwrap();
        fs::create_dir_all(&heavy).unwrap();
        fs::write(light.join("inst3d_0.csv"), SAMPLE).unwrap();
        fs::write(heavy.join("inst3d_0.csv"), SAMPLE).unwrap();

        let report = audit_external_truck_loading_dataset(
            &light,
            &heavy,
            PINNED_UPSTREAM_COMMIT,
        ).unwrap();

        assert_eq!(report.total_instance_count, 2);
        assert!(!report.inventory_complete);
        assert!(!report.structural_audit_clean);
        assert_eq!(report.light.missing_instance_ids.len(), 149);
        assert_eq!(report.heavy.missing_instance_ids.len(), 149);
        assert_eq!(report.light.instances[0].raw_sha256.len(), 64);
        assert!(!report.raw_source_files_embedded);
        assert!(!report.redistribution_authorized);
        assert!(report.semantic_mapping_status.contains("unmapped_columns"));

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn commit_id_must_be_exact_git_sha_length() {
        assert!(git_commit_is_valid(
            "a90cae3e04b1d136d7e64bb0dc8b59c4923205c6"
        ));
        assert!(!git_commit_is_valid("a90cae3e04b1d136d7e64bb0dc8b59c4923205c"));
    }
}
