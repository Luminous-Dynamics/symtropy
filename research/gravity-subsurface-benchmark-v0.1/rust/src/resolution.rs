//! Explicit source-evidence gate for vertical ordinate conversion.
//!
//! Raw ingestion never calls this function automatically. A caller must provide
//! source-specific documentation or an originator clarification. A generic CRS
//! label alone is insufficient when field semantics conflict.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AxisDirection {
    Up,
    Down,
    Unresolved,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolutionBasis {
    SourceSpecificDocumentation,
    OriginatorWrittenClarification,
    GenericCrsMetadataOnly,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerticalResolutionEvidence {
    pub axis_direction: AxisDirection,
    pub basis: ResolutionBasis,
    pub authority: String,
    pub source_uri: String,
    pub evidence_sha256: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedHeight {
    pub height_m_up: f64,
    pub source_axis_direction: AxisDirection,
    pub resolution_authority: String,
    pub resolution_source_uri: String,
    pub resolution_evidence_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolutionError {
    NonFiniteRawValue,
    UnresolvedAxis,
    GenericCrsAloneInsufficient,
    MissingAuthority,
    InvalidSourceUri,
    InvalidEvidenceDigest,
}

/// Convert a raw vertical ordinate to height-positive-up only after the caller
/// supplies source-specific evidence resolving the field/CRS semantics conflict.
///
/// This API validates the evidence envelope and its declared basis; it does not
/// independently authenticate the source document or decide its authority.
pub fn resolve_vertical_to_height_up(
    raw_vertical_ordinate_m: f64,
    evidence: &VerticalResolutionEvidence,
) -> Result<ResolvedHeight, ResolutionError> {
    if !raw_vertical_ordinate_m.is_finite() {
        return Err(ResolutionError::NonFiniteRawValue);
    }
    if evidence.axis_direction == AxisDirection::Unresolved {
        return Err(ResolutionError::UnresolvedAxis);
    }
    if evidence.basis == ResolutionBasis::GenericCrsMetadataOnly {
        return Err(ResolutionError::GenericCrsAloneInsufficient);
    }
    if evidence.authority.trim().is_empty() {
        return Err(ResolutionError::MissingAuthority);
    }
    if !evidence.source_uri.starts_with("https://") {
        return Err(ResolutionError::InvalidSourceUri);
    }
    let digest = evidence.evidence_sha256.as_str();
    if digest.len() != 64
        || !digest
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err(ResolutionError::InvalidEvidenceDigest);
    }

    let height_m_up = match evidence.axis_direction {
        AxisDirection::Up => raw_vertical_ordinate_m,
        AxisDirection::Down => -raw_vertical_ordinate_m,
        AxisDirection::Unresolved => return Err(ResolutionError::UnresolvedAxis),
    };

    Ok(ResolvedHeight {
        height_m_up,
        source_axis_direction: evidence.axis_direction,
        resolution_authority: evidence.authority.clone(),
        resolution_source_uri: evidence.source_uri.clone(),
        resolution_evidence_sha256: evidence.evidence_sha256.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn evidence(direction: AxisDirection, basis: ResolutionBasis) -> VerticalResolutionEvidence {
        VerticalResolutionEvidence {
            axis_direction: direction,
            basis,
            authority: "Originating Geological Survey".to_string(),
            source_uri: "https://example.org/source-specific-resolution.pdf".to_string(),
            evidence_sha256: "a".repeat(64),
        }
    }

    #[test]
    fn unresolved_semantics_are_blocked() {
        assert_eq!(
            resolve_vertical_to_height_up(
                -589.0,
                &evidence(
                    AxisDirection::Unresolved,
                    ResolutionBasis::SourceSpecificDocumentation
                )
            ),
            Err(ResolutionError::UnresolvedAxis)
        );
    }

    #[test]
    fn generic_crs_label_alone_is_blocked() {
        assert_eq!(
            resolve_vertical_to_height_up(
                -589.0,
                &evidence(AxisDirection::Down, ResolutionBasis::GenericCrsMetadataOnly)
            ),
            Err(ResolutionError::GenericCrsAloneInsufficient)
        );
    }

    #[test]
    fn source_specific_down_axis_is_explicitly_converted() {
        let resolved = resolve_vertical_to_height_up(
            -589.0,
            &evidence(
                AxisDirection::Down,
                ResolutionBasis::OriginatorWrittenClarification,
            ),
        )
        .unwrap();
        assert_eq!(resolved.height_m_up, 589.0);
        assert_eq!(resolved.source_axis_direction, AxisDirection::Down);
    }

    #[test]
    fn source_specific_up_axis_is_preserved() {
        let resolved = resolve_vertical_to_height_up(
            589.0,
            &evidence(
                AxisDirection::Up,
                ResolutionBasis::SourceSpecificDocumentation,
            ),
        )
        .unwrap();
        assert_eq!(resolved.height_m_up, 589.0);
    }

    #[test]
    fn invalid_or_missing_evidence_is_blocked() {
        let mut e = evidence(
            AxisDirection::Up,
            ResolutionBasis::SourceSpecificDocumentation,
        );
        e.evidence_sha256 = "not-a-digest".to_string();
        assert_eq!(
            resolve_vertical_to_height_up(1.0, &e),
            Err(ResolutionError::InvalidEvidenceDigest)
        );
    }

    #[test]
    fn non_finite_raw_value_is_blocked() {
        assert_eq!(
            resolve_vertical_to_height_up(
                f64::NAN,
                &evidence(
                    AxisDirection::Up,
                    ResolutionBasis::SourceSpecificDocumentation
                )
            ),
            Err(ResolutionError::NonFiniteRawValue)
        );
    }
}
