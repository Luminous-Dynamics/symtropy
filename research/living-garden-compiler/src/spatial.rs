//! Deterministic site-local geometry checks for proposed garden layouts.
//!
//! v0.1 supports rectangular site bounds and oriented rectangular envelopes.
//! Clearances enlarge each footprint along its local axes. This is deliberately
//! conservative at envelope corners and is not a survey, CAD, GIS, or building
//! code engine. All coordinates and dimensions are metres in one declared,
//! site-local, right-handed metric frame.

use crate::GateState;
use std::collections::HashSet;

const FLOAT_TOLERANCE_M: f64 = 1.0e-9;

#[derive(Debug, Clone, PartialEq)]
pub enum GeometryError {
    NonFinite(&'static str),
    NonPositive(&'static str),
    Negative(&'static str),
    InvalidSiteBounds,
    BoundaryClearanceConsumesSite,
    EmptyCoordinateFrameId,
    EmptyFeatureId,
    DuplicateFeatureId(String),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SiteBounds {
    pub min_x_m: f64,
    pub min_y_m: f64,
    pub max_x_m: f64,
    pub max_y_m: f64,
}

/// A rectangular reserved envelope centered at (center_x_m, center_y_m).
///
/// width_m/depth_m describe the physical or mature-size footprint. The
/// edge_clearance_m is added on all four sides in the footprint's local frame.
/// heading_radians is measured counter-clockwise from the frame's positive X
/// axis. Use a canopy/root-zone bounding envelope when that is the constraint.
#[derive(Debug, Clone, PartialEq)]
pub struct SpatialFootprint {
    pub id: String,
    pub center_x_m: f64,
    pub center_y_m: f64,
    pub width_m: f64,
    pub depth_m: f64,
    pub heading_radians: f64,
    pub edge_clearance_m: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SpatialLayoutInput {
    /// Identifier for the upstream surveyed coordinate frame and transform.
    /// This crate does not perform geodetic or projected-CRS transformations.
    pub coordinate_frame_id: String,
    pub site_bounds: SiteBounds,
    pub site_boundary_clearance_m: f64,
    /// PASS means the site boundary and its reference frame have been reviewed.
    pub boundary_survey_review: GateState,
    /// PASS means required fixed features/obstacles have a reviewed inventory.
    /// UNASSESSED must never be interpreted as an empty obstacle set.
    pub obstacle_inventory_review: GateState,
    pub features: Vec<SpatialFootprint>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialState {
    Clear,
    Blocked,
    Unassessed,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum SpatialIssue {
    OutsideSiteClearance {
        feature_id: String,
    },
    InsufficientClearance {
        first_feature_id: String,
        second_feature_id: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpatialAssessment {
    pub state: SpatialState,
    pub boundary_survey_review: GateState,
    pub obstacle_inventory_review: GateState,
    pub issues: Vec<SpatialIssue>,
}

fn finite(name: &'static str, value: f64) -> Result<(), GeometryError> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(GeometryError::NonFinite(name))
    }
}

fn non_negative(name: &'static str, value: f64) -> Result<(), GeometryError> {
    finite(name, value)?;
    if value < 0.0 {
        Err(GeometryError::Negative(name))
    } else {
        Ok(())
    }
}

fn positive(name: &'static str, value: f64) -> Result<(), GeometryError> {
    finite(name, value)?;
    if value <= 0.0 {
        Err(GeometryError::NonPositive(name))
    } else {
        Ok(())
    }
}

fn validate(input: &SpatialLayoutInput) -> Result<(), GeometryError> {
    if input.coordinate_frame_id.trim().is_empty() {
        return Err(GeometryError::EmptyCoordinateFrameId);
    }

    let b = input.site_bounds;
    finite("site.min_x_m", b.min_x_m)?;
    finite("site.min_y_m", b.min_y_m)?;
    finite("site.max_x_m", b.max_x_m)?;
    finite("site.max_y_m", b.max_y_m)?;
    if b.min_x_m >= b.max_x_m || b.min_y_m >= b.max_y_m {
        return Err(GeometryError::InvalidSiteBounds);
    }

    non_negative(
        "site_boundary_clearance_m",
        input.site_boundary_clearance_m,
    )?;
    let inner_min_x = b.min_x_m + input.site_boundary_clearance_m;
    let inner_min_y = b.min_y_m + input.site_boundary_clearance_m;
    let inner_max_x = b.max_x_m - input.site_boundary_clearance_m;
    let inner_max_y = b.max_y_m - input.site_boundary_clearance_m;
    finite("site.inner_min_x_m", inner_min_x)?;
    finite("site.inner_min_y_m", inner_min_y)?;
    finite("site.inner_max_x_m", inner_max_x)?;
    finite("site.inner_max_y", inner_max_y)?;
    if inner_min_x >= inner_max_x || inner_min_y >= inner_max_y {
        return Err(GeometryError::BoundaryClearanceConsumesSite);
    }

    let mut ids = HashSet::with_capacity(input.features.len());
    for feature in &input.features {
        if feature.id.trim().is_empty() {
            return Err(GeometryError::EmptyFeatureId);
        }
        if !ids.insert(feature.id.as_str()) {
            return Err(GeometryError::DuplicateFeatureId(feature.id.clone()));
        }

        finite("feature.center_x_m", feature.center_x_m)?;
        finite("feature.center_y_m", feature.center_y_m)?;
        positive("feature.width_m", feature.width_m)?;
        positive("feature.depth_m", feature.depth_m)?;
        finite("feature.heading_radians", feature.heading_radians)?;
        non_negative("feature.edge_clearance_m", feature.edge_clearance_m)?;

        // Reject finite inputs whose derived envelope dimensions overflow.
        let half_width = feature.width_m * 0.5 + feature.edge_clearance_m;
        let half_depth = feature.depth_m * 0.5 + feature.edge_clearance_m;
        finite("feature.envelope_half_width_m", half_width)?;
        finite("feature.envelope_half_depth_m", half_depth)?;
    }
    Ok(())
}

fn envelope_corners(
    feature: &SpatialFootprint,
) -> Result<[(f64, f64); 4], GeometryError> {
    let (sin_heading, cos_heading) = feature.heading_radians.sin_cos();
    let half_width = feature.width_m * 0.5 + feature.edge_clearance_m;
    let half_depth = feature.depth_m * 0.5 + feature.edge_clearance_m;

    let ux = cos_heading * half_width;
    let uy = sin_heading * half_width;
    let vx = -sin_heading * half_depth;
    let vy = cos_heading * half_depth;

    let corners = [
        (feature.center_x_m - ux - vx, feature.center_y_m - uy - vy),
        (feature.center_x_m + ux - vx, feature.center_y_m + uy - vy),
        (feature.center_x_m + ux + vx, feature.center_y_m + uy + vy),
        (feature.center_x_m - ux + vx, feature.center_y_m - uy + vy),
    ];

    for (x, y) in corners {
        finite("feature.envelope_corner_x_m", x)?;
        finite("feature.envelope_corner_y_m", y)?;
    }
    Ok(corners)
}

fn within_site_clearance(
    feature: &SpatialFootprint,
    bounds: SiteBounds,
    boundary_clearance_m: f64,
) -> Result<bool, GeometryError> {
    let min_x = bounds.min_x_m + boundary_clearance_m;
    let min_y = bounds.min_y_m + boundary_clearance_m;
    let max_x = bounds.max_x_m - boundary_clearance_m;
    let max_y = bounds.max_y_m - boundary_clearance_m;

    for (x, y) in envelope_corners(feature)? {
        if x < min_x - FLOAT_TOLERANCE_M
            || x > max_x + FLOAT_TOLERANCE_M
            || y < min_y - FLOAT_TOLERANCE_M
            || y > max_y + FLOAT_TOLERANCE_M
        {
            return Ok(false);
        }
    }
    Ok(true)
}

fn separated_on_axis(
    first: &SpatialFootprint,
    second: &SpatialFootprint,
    axis_x: f64,
    axis_y: f64,
) -> Result<bool, GeometryError> {
    let (sin_a, cos_a) = first.heading_radians.sin_cos();
    let (sin_b, cos_b) = second.heading_radians.sin_cos();

    let first_half_width = first.width_m * 0.5 + first.edge_clearance_m;
    let first_half_depth = first.depth_m * 0.5 + first.edge_clearance_m;
    let second_half_width = second.width_m * 0.5 + second.edge_clearance_m;
    let second_half_depth = second.depth_m * 0.5 + second.edge_clearance_m;

    // Projection radius of each oriented rectangle on the candidate SAT axis.
    let first_radius = first_half_width * (cos_a * axis_x + sin_a * axis_y).abs()
        + first_half_depth * (-sin_a * axis_x + cos_a * axis_y).abs();
    let second_radius = second_half_width * (cos_b * axis_x + sin_b * axis_y).abs()
        + second_half_depth * (-sin_b * axis_x + cos_b * axis_y).abs();

    let delta_x = second.center_x_m - first.center_x_m;
    let delta_y = second.center_y_m - first.center_y_m;
    let projected_distance = (delta_x * axis_x + delta_y * axis_y).abs();
    let required_separation = first_radius + second_radius;

    finite("pairwise.projection_radius_first", first_radius)?;
    finite("pairwise.projection_radius_second", second_radius)?;
    finite("pairwise.projected_distance", projected_distance)?;
    finite("pairwise.required_separation", required_separation)?;

    // Touching reserved envelopes satisfy the stated clearance. The tiny
    // tolerance only absorbs floating-point roundoff; it is not survey accuracy.
    Ok(projected_distance >= required_separation - FLOAT_TOLERANCE_M)
}

/// Returns true when two clearance-expanded oriented rectangles do not overlap.
///
/// The separating-axis theorem is exact for the rectangular envelopes used by
/// v0.1. Because edge clearances expand each rectangle in its own local axes,
/// corner clearances are conservative compared with a rounded Euclidean buffer.
fn envelopes_are_separated(
    first: &SpatialFootprint,
    second: &SpatialFootprint,
) -> Result<bool, GeometryError> {
    let (sin_a, cos_a) = first.heading_radians.sin_cos();
    let (sin_b, cos_b) = second.heading_radians.sin_cos();
    let axes = [
        (cos_a, sin_a),
        (-sin_a, cos_a),
        (cos_b, sin_b),
        (-sin_b, cos_b),
    ];

    for (axis_x, axis_y) in axes {
        if separated_on_axis(first, second, axis_x, axis_y)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Evaluate a proposed layout without inferring missing survey information.
///
/// A layout is CLEAR only when the boundary survey and obstacle inventory are
/// both PASS and no geometric conflicts are found. This result is not a
/// construction permit and does not validate utilities, easements, access law,
/// drainage, or codes.
pub fn evaluate_spatial_layout(
    input: &SpatialLayoutInput,
) -> Result<SpatialAssessment, GeometryError> {
    validate(input)?;

    let mut issues = Vec::new();
    for feature in &input.features {
        if !within_site_clearance(
            feature,
            input.site_bounds,
            input.site_boundary_clearance_m,
        )? {
            issues.push(SpatialIssue::OutsideSiteClearance {
                feature_id: feature.id.clone(),
            });
        }
    }

    for first_index in 0..input.features.len() {
        for second_index in (first_index + 1)..input.features.len() {
            let first = &input.features[first_index];
            let second = &input.features[second_index];
            if !envelopes_are_separated(first, second)? {
                let (first_feature_id, second_feature_id) = if first.id <= second.id {
                    (first.id.clone(), second.id.clone())
                } else {
                    (second.id.clone(), first.id.clone())
                };
                issues.push(SpatialIssue::InsufficientClearance {
                    first_feature_id,
                    second_feature_id,
                });
            }
        }
    }

    // Normalize issue order by stable IDs, independent of feature insertion order.
    issues.sort();

    let evidence_failed = input.boundary_survey_review == GateState::Fail
        || input.obstacle_inventory_review == GateState::Fail;
    let evidence_unassessed = input.boundary_survey_review == GateState::Unassessed
        || input.obstacle_inventory_review == GateState::Unassessed;

    let state = if evidence_failed || !issues.is_empty() {
        SpatialState::Blocked
    } else if evidence_unassessed {
        SpatialState::Unassessed
    } else {
        SpatialState::Clear
    };

    Ok(SpatialAssessment {
        state,
        boundary_survey_review: input.boundary_survey_review,
        obstacle_inventory_review: input.obstacle_inventory_review,
        issues,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::FRAC_PI_2;

    fn feature(
        id: &str,
        x: f64,
        y: f64,
        width: f64,
        depth: f64,
        heading: f64,
        clearance: f64,
    ) -> SpatialFootprint {
        SpatialFootprint {
            id: id.to_owned(),
            center_x_m: x,
            center_y_m: y,
            width_m: width,
            depth_m: depth,
            heading_radians: heading,
            edge_clearance_m: clearance,
        }
    }

    fn input(features: Vec<SpatialFootprint>) -> SpatialLayoutInput {
        SpatialLayoutInput {
            coordinate_frame_id: "site-local-metric-v1".to_owned(),
            site_bounds: SiteBounds {
                min_x_m: 0.0,
                min_y_m: 0.0,
                max_x_m: 10.0,
                max_y_m: 10.0,
            },
            site_boundary_clearance_m: 0.0,
            boundary_survey_review: GateState::Pass,
            obstacle_inventory_review: GateState::Pass,
            features,
        }
    }

    #[test]
    fn disjoint_rectangles_with_sufficient_clearance_are_clear() {
        let result = evaluate_spatial_layout(&input(vec![
            feature("bed-a", 2.0, 2.0, 1.0, 1.0, 0.0, 0.25),
            feature("bed-b", 4.0, 2.0, 1.0, 1.0, 0.0, 0.25),
        ]))
        .expect("valid geometry");
        assert_eq!(result.state, SpatialState::Clear);
        assert!(result.issues.is_empty());
    }

    #[test]
    fn touching_reserved_envelopes_satisfy_clearance() {
        let result = evaluate_spatial_layout(&input(vec![
            feature("bed-a", 2.0, 2.0, 1.0, 1.0, 0.0, 0.5),
            feature("bed-b", 4.0, 2.0, 1.0, 1.0, 0.0, 0.5),
        ]))
        .expect("valid geometry");
        assert_eq!(result.state, SpatialState::Clear);
    }

    #[test]
    fn overlapping_rectangles_are_reported_with_stable_ids() {
        let result = evaluate_spatial_layout(&input(vec![
            feature("bed-a", 2.0, 2.0, 2.0, 1.0, 0.0, 0.0),
            feature("tank", 3.0, 2.0, 1.0, 1.0, 0.0, 0.0),
        ]))
        .expect("valid geometry");
        assert_eq!(result.state, SpatialState::Blocked);
        assert_eq!(
            result.issues,
            vec![SpatialIssue::InsufficientClearance {
                first_feature_id: "bed-a".to_owned(),
                second_feature_id: "tank".to_owned(),
            }]
        );
    }

    #[test]
    fn rotated_crossing_rectangles_are_detected() {
        let result = evaluate_spatial_layout(&input(vec![
            feature("long-bed", 5.0, 5.0, 6.0, 0.25, 0.0, 0.0),
            feature("cross-bed", 5.0, 5.0, 6.0, 0.25, FRAC_PI_2, 0.0),
        ]))
        .expect("valid geometry");
        assert_eq!(result.state, SpatialState::Blocked);
        assert_eq!(result.issues.len(), 1);
    }

    #[test]
    fn rotated_footprint_must_fit_inside_boundary_clearance() {
        let mut layout = input(vec![feature(
            "tree-canopy",
            0.8,
            0.8,
            2.0,
            1.0,
            FRAC_PI_2 / 2.0,
            0.0,
        )]);
        layout.site_boundary_clearance_m = 0.1;
        let result = evaluate_spatial_layout(&layout).expect("valid geometry");
        assert_eq!(result.state, SpatialState::Blocked);
        assert_eq!(
            result.issues,
            vec![SpatialIssue::OutsideSiteClearance {
                feature_id: "tree-canopy".to_owned(),
            }]
        );
    }

    #[test]
    fn unassessed_obstacle_inventory_never_returns_clear() {
        let mut layout = input(Vec::new());
        layout.obstacle_inventory_review = GateState::Unassessed;
        let result = evaluate_spatial_layout(&layout).expect("valid site bounds");
        assert_eq!(result.state, SpatialState::Unassessed);
    }

    #[test]
    fn known_geometry_conflict_blocks_even_when_survey_is_unassessed() {
        let mut layout = input(vec![
            feature("a", 2.0, 2.0, 2.0, 2.0, 0.0, 0.0),
            feature("b", 2.5, 2.0, 2.0, 2.0, 0.0, 0.0),
        ]);
        layout.boundary_survey_review = GateState::Unassessed;
        let result = evaluate_spatial_layout(&layout).expect("valid input numbers");
        assert_eq!(result.state, SpatialState::Blocked);
    }

    #[test]
    fn duplicate_feature_ids_are_rejected() {
        let result = evaluate_spatial_layout(&input(vec![
            feature("same", 2.0, 2.0, 1.0, 1.0, 0.0, 0.0),
            feature("same", 5.0, 5.0, 1.0, 1.0, 0.0, 0.0),
        ]));
        assert_eq!(
            result,
            Err(GeometryError::DuplicateFeatureId("same".to_owned()))
        );
    }

    #[test]
    fn zero_sized_footprint_is_rejected() {
        let result = evaluate_spatial_layout(&input(vec![feature(
            "bad",
            2.0,
            2.0,
            0.0,
            1.0,
            0.0,
            0.0,
        )]));
        assert_eq!(
            result,
            Err(GeometryError::NonPositive("feature.width_m"))
        );
    }

    #[test]
    fn non_finite_heading_is_rejected() {
        let result = evaluate_spatial_layout(&input(vec![feature(
            "bad",
            2.0,
            2.0,
            1.0,
            1.0,
            f64::NAN,
            0.0,
        )]));
        assert_eq!(
            result,
            Err(GeometryError::NonFinite("feature.heading_radians"))
        );
    }

    #[test]
    fn normalized_issue_report_is_stable_under_feature_permutation() {
        let a = feature("a", 2.0, 2.0, 2.0, 2.0, 0.0, 0.0);
        let b = feature("b", 2.5, 2.0, 2.0, 2.0, 0.0, 0.0);
        let c = feature("c", 7.0, 7.0, 1.0, 1.0, 0.0, 0.0);
        let first = evaluate_spatial_layout(&input(vec![a.clone(), b.clone(), c.clone()]))
            .expect("valid geometry");
        let permuted = evaluate_spatial_layout(&input(vec![c, b, a]))
            .expect("valid geometry");
        assert_eq!(first, permuted);
    }

    #[test]
    fn common_translation_preserves_geometry_assessment() {
        let mut original = input(vec![
            feature("a", 2.0, 2.0, 2.0, 1.0, 0.2, 0.1),
            feature("b", 2.5, 2.0, 2.0, 1.0, -0.1, 0.1),
        ]);
        let before = evaluate_spatial_layout(&original).expect("valid geometry");

        let dx = 100.0;
        let dy = -40.0;
        original.site_bounds.min_x_m += dx;
        original.site_bounds.max_x_m += dx;
        original.site_bounds.min_y_m += dy;
        original.site_bounds.max_y_m += dy;
        for item in &mut original.features {
            item.center_x_m += dx;
            item.center_y_m += dy;
        }
        let after = evaluate_spatial_layout(&original).expect("translated geometry");
        assert_eq!(before, after);
    }

    #[test]
    fn common_quarter_turn_preserves_conflicts_on_square_site() {
        let mut original = input(vec![
            feature("a", 3.0, 3.0, 2.0, 1.0, 0.2, 0.0),
            feature("b", 3.4, 3.1, 2.0, 1.0, -0.1, 0.0),
        ]);
        let before = evaluate_spatial_layout(&original).expect("valid geometry");

        for item in &mut original.features {
            let dx = item.center_x_m - 5.0;
            let dy = item.center_y_m - 5.0;
            item.center_x_m = 5.0 - dy;
            item.center_y_m = 5.0 + dx;
            item.heading_radians += FRAC_PI_2;
        }
        let after = evaluate_spatial_layout(&original).expect("rotated geometry");
        assert_eq!(before, after);
    }

    #[test]
    fn footprint_touching_inset_site_boundary_is_valid() {
        let mut layout = input(vec![feature(
            "bed",
            1.0,
            1.0,
            1.0,
            1.0,
            0.0,
            0.0,
        )]);
        layout.site_boundary_clearance_m = 0.5;
        let result = evaluate_spatial_layout(&layout).expect("valid geometry");
        assert_eq!(result.state, SpatialState::Clear);
    }

    #[test]
    fn unassessed_boundary_survey_never_returns_clear() {
        let mut layout = input(Vec::new());
        layout.boundary_survey_review = GateState::Unassessed;
        let result = evaluate_spatial_layout(&layout).expect("valid site bounds");
        assert_eq!(result.state, SpatialState::Unassessed);
    }

    #[test]
    fn failed_obstacle_inventory_blocks_layout() {
        let mut layout = input(Vec::new());
        layout.obstacle_inventory_review = GateState::Fail;
        let result = evaluate_spatial_layout(&layout).expect("valid site bounds");
        assert_eq!(result.state, SpatialState::Blocked);
    }

    #[test]
    fn empty_coordinate_frame_id_is_rejected() {
        let mut layout = input(Vec::new());
        layout.coordinate_frame_id.clear();
        assert_eq!(
            evaluate_spatial_layout(&layout),
            Err(GeometryError::EmptyCoordinateFrameId)
        );
    }

    #[test]
    fn boundary_clearance_cannot_consume_entire_site() {
        let mut layout = input(Vec::new());
        layout.site_boundary_clearance_m = 5.0;
        assert_eq!(
            evaluate_spatial_layout(&layout),
            Err(GeometryError::BoundaryClearanceConsumesSite)
        );
    }
}
