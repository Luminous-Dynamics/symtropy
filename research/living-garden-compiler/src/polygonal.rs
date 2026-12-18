//! Polygonal site and keep-out feasibility with adaptive-precision predicates.
//!
//! All coordinates are site-local metres in one documented metric frame.
//! Polygon rings are required to be explicitly closed. The kernel is
//! conservative: parcel components may not touch, and hole rings may not touch
//! their shell or one another. Shared feature boundaries are allowed; any
//! positive-area interior overlap is a conflict.
//!
//! This module does not buffer polygons. Callers must provide already-expanded
//! reserved envelopes (including path, root-zone, access, and construction
//! clearances). It is not a cadastral survey validator or legal boundary tool.

use crate::GateState;
use robust::{orient2d, Coord as RobustCoord};
use std::collections::HashSet;

const MAX_ABS_SITE_LOCAL_METRES: f64 = 10_000_000.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MetricPoint {
    pub x_m: f64,
    pub y_m: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PolygonRing {
    /// The first and last points must be exactly equal.
    pub vertices: Vec<MetricPoint>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PolygonComponent {
    pub exterior: PolygonRing,
    pub holes: Vec<PolygonRing>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PolygonalSite {
    /// Components must be disjoint and must not touch.
    pub components: Vec<PolygonComponent>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PolygonFeature {
    pub id: String,
    /// A simple, closed ring describing the complete reserved envelope.
    pub envelope: PolygonRing,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PolygonLayoutInput {
    pub coordinate_frame_id: String,
    pub site: PolygonalSite,
    pub boundary_survey_review: GateState,
    pub obstacle_inventory_review: GateState,
    pub features: Vec<PolygonFeature>,
    /// Fixed obstacles and no-build zones, already expanded by required clearance.
    pub keep_outs: Vec<PolygonFeature>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolygonSpatialState {
    Clear,
    Blocked,
    Unassessed,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum PolygonIssue {
    FeatureOutsideSite {
        feature_id: String,
    },
    FeatureOverlap {
        first_feature_id: String,
        second_feature_id: String,
    },
    KeepOutIntrusion {
        feature_id: String,
        keep_out_id: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolygonSpatialAssessment {
    pub state: PolygonSpatialState,
    pub boundary_survey_review: GateState,
    pub obstacle_inventory_review: GateState,
    pub issues: Vec<PolygonIssue>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolygonGeometryError {
    EmptyCoordinateFrameId,
    EmptySite,
    EmptyFeatureId,
    DuplicateFeatureId(String),
    NonFiniteCoordinate,
    CoordinateOutOfSupportedRange,
    RingTooShort,
    RingNotClosed,
    ConsecutiveDuplicateVertex,
    DegenerateRing,
    SelfIntersectingRing,
    HoleOutsideShell,
    HoleBoundaryIntersection,
    OverlappingHoles,
    OverlappingSiteComponents,
    KeepOutOutsideSite(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PointLocation {
    Outside,
    Boundary,
    Inside,
}

fn robust_orientation(a: MetricPoint, b: MetricPoint, c: MetricPoint) -> i8 {
    let determinant = orient2d(
        RobustCoord {
            x: a.x_m,
            y: a.y_m,
        },
        RobustCoord {
            x: b.x_m,
            y: b.y_m,
        },
        RobustCoord {
            x: c.x_m,
            y: c.y_m,
        },
    );

    if determinant > 0.0 {
        1
    } else if determinant < 0.0 {
        -1
    } else {
        0
    }
}

fn point_on_segment(point: MetricPoint, a: MetricPoint, b: MetricPoint) -> bool {
    robust_orientation(a, b, point) == 0
        && point.x_m >= a.x_m.min(b.x_m)
        && point.x_m <= a.x_m.max(b.x_m)
        && point.y_m >= a.y_m.min(b.y_m)
        && point.y_m <= a.y_m.max(b.y_m)
}

fn segments_intersect(a: MetricPoint, b: MetricPoint, c: MetricPoint, d: MetricPoint) -> bool {
    let o1 = robust_orientation(a, b, c);
    let o2 = robust_orientation(a, b, d);
    let o3 = robust_orientation(c, d, a);
    let o4 = robust_orientation(c, d, b);

    if o1 != o2 && o3 != o4 && o1 != 0 && o2 != 0 && o3 != 0 && o4 != 0 {
        return true;
    }

    (o1 == 0 && point_on_segment(c, a, b))
        || (o2 == 0 && point_on_segment(d, a, b))
        || (o3 == 0 && point_on_segment(a, c, d))
        || (o4 == 0 && point_on_segment(b, c, d))
}

fn segments_properly_cross(
    a: MetricPoint,
    b: MetricPoint,
    c: MetricPoint,
    d: MetricPoint,
) -> bool {
    let o1 = robust_orientation(a, b, c);
    let o2 = robust_orientation(a, b, d);
    let o3 = robust_orientation(c, d, a);
    let o4 = robust_orientation(c, d, b);

    o1 * o2 < 0 && o3 * o4 < 0
}

fn ring_edges(ring: &PolygonRing) -> impl Iterator<Item = (MetricPoint, MetricPoint)> + '_ {
    ring.vertices.windows(2).map(|pair| (pair[0], pair[1]))
}

fn rings_intersect(a: &PolygonRing, b: &PolygonRing) -> bool {
    ring_edges(a).any(|(a0, a1)| {
        ring_edges(b).any(|(b0, b1)| segments_intersect(a0, a1, b0, b1))
    })
}

fn rings_properly_cross(a: &PolygonRing, b: &PolygonRing) -> bool {
    ring_edges(a).any(|(a0, a1)| {
        ring_edges(b).any(|(b0, b1)| segments_properly_cross(a0, a1, b0, b1))
    })
}

fn point_location(point: MetricPoint, ring: &PolygonRing) -> PointLocation {
    let mut winding_number = 0_i32;

    for (a, b) in ring_edges(ring) {
        if point_on_segment(point, a, b) {
            return PointLocation::Boundary;
        }

        if a.y_m <= point.y_m {
            if b.y_m > point.y_m && robust_orientation(a, b, point) > 0 {
                winding_number += 1;
            }
        } else if b.y_m <= point.y_m && robust_orientation(a, b, point) < 0 {
            winding_number -= 1;
        }
    }

    if winding_number == 0 {
        PointLocation::Outside
    } else {
        PointLocation::Inside
    }
}

fn strict_point_in_polygon(point: MetricPoint, ring: &PolygonRing) -> bool {
    point_location(point, ring) == PointLocation::Inside
}

fn validate_ring(ring: &PolygonRing) -> Result<(), PolygonGeometryError> {
    if ring.vertices.len() < 4 {
        return Err(PolygonGeometryError::RingTooShort);
    }

    for point in &ring.vertices {
        if !point.x_m.is_finite() || !point.y_m.is_finite() {
            return Err(PolygonGeometryError::NonFiniteCoordinate);
        }
        if point.x_m.abs() > MAX_ABS_SITE_LOCAL_METRES
            || point.y_m.abs() > MAX_ABS_SITE_LOCAL_METRES
        {
            return Err(PolygonGeometryError::CoordinateOutOfSupportedRange);
        }
    }

    let first = ring.vertices[0];
    let last = *ring.vertices.last().expect("ring length was checked");
    if first != last {
        return Err(PolygonGeometryError::RingNotClosed);
    }

    for pair in ring.vertices.windows(2) {
        if pair[0] == pair[1] {
            return Err(PolygonGeometryError::ConsecutiveDuplicateVertex);
        }
    }

    let edge_count = ring.vertices.len() - 1;
    let has_non_collinear_turn = (0..edge_count).any(|index| {
        let a = ring.vertices[index];
        let b = ring.vertices[(index + 1) % edge_count];
        let c = ring.vertices[(index + 2) % edge_count];
        robust_orientation(a, b, c) != 0
    });
    if !has_non_collinear_turn {
        return Err(PolygonGeometryError::DegenerateRing);
    }

    // Non-adjacent edges may not cross, overlap, or touch. Adjacent edges share
    // one endpoint by construction and are deliberately excluded.
    for first_index in 0..edge_count {
        let a = ring.vertices[first_index];
        let b = ring.vertices[first_index + 1];
        for second_index in (first_index + 1)..edge_count {
            if second_index == first_index + 1
                || (first_index == 0 && second_index == edge_count - 1)
            {
                continue;
            }
            let c = ring.vertices[second_index];
            let d = ring.vertices[second_index + 1];
            if segments_intersect(a, b, c, d) {
                return Err(PolygonGeometryError::SelfIntersectingRing);
            }
        }
    }

    Ok(())
}

fn ring_has_interior_point(ring: &PolygonRing) -> Option<MetricPoint> {
    let mut ys: Vec<f64> = ring.vertices.iter().map(|point| point.y_m).collect();
    ys.sort_by(f64::total_cmp);
    ys.dedup_by(|left, right| *left == *right);

    for pair in ys.windows(2) {
        let y = pair[0] * 0.5 + pair[1] * 0.5;
        if !y.is_finite() || y <= pair[0] || y >= pair[1] {
            continue;
        }

        let mut intersections = Vec::new();
        for (a, b) in ring_edges(ring) {
            if (a.y_m > y) == (b.y_m > y) {
                continue;
            }
            let ratio = (y - a.y_m) / (b.y_m - a.y_m);
            let x = a.x_m + ratio * (b.x_m - a.x_m);
            if x.is_finite() {
                intersections.push(x);
            }
        }

        intersections.sort_by(f64::total_cmp);
        for xs in intersections.chunks_exact(2) {
            let x = xs[0] * 0.5 + xs[1] * 0.5;
            let candidate = MetricPoint { x_m: x, y_m: y };
            if x.is_finite() && strict_point_in_polygon(candidate, ring) {
                return Some(candidate);
            }
        }
    }
    None
}

fn polygon_interiors_intersect(a: &PolygonRing, b: &PolygonRing) -> bool {
    if rings_properly_cross(a, b) {
        return true;
    }

    if a.vertices[..a.vertices.len() - 1]
        .iter()
        .any(|point| strict_point_in_polygon(*point, b))
        || b.vertices[..b.vertices.len() - 1]
            .iter()
            .any(|point| strict_point_in_polygon(*point, a))
    {
        return true;
    }

    // This catches coincident boundaries and strict containment when no
    // vertices lie in the other ring. A point-on-surface is obtained from a
    // scanline between vertex levels, not from an unsafe polygon centroid.
    ring_has_interior_point(a)
        .is_some_and(|point| strict_point_in_polygon(point, b))
        || ring_has_interior_point(b)
            .is_some_and(|point| strict_point_in_polygon(point, a))
}

fn validate_component(component: &PolygonComponent) -> Result<(), PolygonGeometryError> {
    validate_ring(&component.exterior)?;
    for hole in &component.holes {
        validate_ring(hole)?;
        if rings_intersect(&component.exterior, hole)
            || hole.vertices[..hole.vertices.len() - 1]
                .iter()
                .any(|point| point_location(*point, &component.exterior) != PointLocation::Inside)
        {
            return Err(PolygonGeometryError::HoleOutsideShell);
        }
    }

    for first_index in 0..component.holes.len() {
        for second_index in (first_index + 1)..component.holes.len() {
            let first = &component.holes[first_index];
            let second = &component.holes[second_index];
            if rings_intersect(first, second) || polygon_interiors_intersect(first, second) {
                return Err(PolygonGeometryError::OverlappingHoles);
            }
        }
    }
    Ok(())
}

fn validate_site(site: &PolygonalSite) -> Result<(), PolygonGeometryError> {
    if site.components.is_empty() {
        return Err(PolygonGeometryError::EmptySite);
    }

    for component in &site.components {
        validate_component(component)?;
    }

    for first_index in 0..site.components.len() {
        for second_index in (first_index + 1)..site.components.len() {
            let first = &site.components[first_index].exterior;
            let second = &site.components[second_index].exterior;
            if rings_intersect(first, second) || polygon_interiors_intersect(first, second) {
                return Err(PolygonGeometryError::OverlappingSiteComponents);
            }
        }
    }
    Ok(())
}

fn component_covers_ring(component: &PolygonComponent, feature: &PolygonRing) -> bool {
    // A connected feature envelope must be contained in one parcel component.
    for point in &feature.vertices[..feature.vertices.len() - 1] {
        if point_location(*point, &component.exterior) == PointLocation::Outside {
            return false;
        }
        if component
            .holes
            .iter()
            .any(|hole| point_location(*point, hole) == PointLocation::Inside)
        {
            return false;
        }
    }

    // Vertex inclusion alone is insufficient for concave parcels: a long
    // feature edge can leave and re-enter the parcel. Detect proper crossings
    // and test edge midpoints against the shell and each hole.
    for (a, b) in ring_edges(feature) {
        let midpoint = MetricPoint {
            x_m: a.x_m * 0.5 + b.x_m * 0.5,
            y_m: a.y_m * 0.5 + b.y_m * 0.5,
        };
        if !midpoint.x_m.is_finite() || !midpoint.y_m.is_finite() {
            return false;
        }
        if point_location(midpoint, &component.exterior) == PointLocation::Outside {
            return false;
        }
        if component
            .holes
            .iter()
            .any(|hole| point_location(midpoint, hole) == PointLocation::Inside)
        {
            return false;
        }
        if rings_properly_cross(feature, &component.exterior)
            || component
                .holes
                .iter()
                .any(|hole| rings_properly_cross(feature, hole))
        {
            return false;
        }
    }

    // A footprint can completely cover a parcel hole without any feature
    // vertex entering it. Test a point strictly inside each hole as well.
    for hole in &component.holes {
        let Some(sample) = ring_has_interior_point(hole) else {
            return false;
        };
        if strict_point_in_polygon(sample, feature) {
            return false;
        }
    }

    true
}

fn site_covers_ring(site: &PolygonalSite, feature: &PolygonRing) -> bool {
    site.components
        .iter()
        .any(|component| component_covers_ring(component, feature))
}

fn validate_layout(input: &PolygonLayoutInput) -> Result<(), PolygonGeometryError> {
    if input.coordinate_frame_id.trim().is_empty() {
        return Err(PolygonGeometryError::EmptyCoordinateFrameId);
    }
    validate_site(&input.site)?;

    let mut ids = HashSet::new();
    for feature in input.features.iter().chain(input.keep_outs.iter()) {
        if feature.id.trim().is_empty() {
            return Err(PolygonGeometryError::EmptyFeatureId);
        }
        if !ids.insert(feature.id.as_str()) {
            return Err(PolygonGeometryError::DuplicateFeatureId(
                feature.id.clone(),
            ));
        }
        validate_ring(&feature.envelope)?;
    }

    for keep_out in &input.keep_outs {
        if !site_covers_ring(&input.site, &keep_out.envelope) {
            return Err(PolygonGeometryError::KeepOutOutsideSite(
                keep_out.id.clone(),
            ));
        }
    }

    Ok(())
}

/// Evaluate arbitrary simple polygon envelopes against a concave/multipart site.
///
/// Site components may contain interior rings (holes). Any feature touching
/// the site exterior is allowed, but leaving the site, crossing into a hole,
/// or spanning disconnected components is blocked. Feature/feature and
/// feature/keep-out conflicts require positive-area interior intersection;
/// shared edges or a point touch alone satisfy clearance.
///
/// This uses Shewchuk-style adaptive-precision orientation predicates. Polygon
/// constructions and scanline sample coordinates remain IEEE-754 f64, so the
/// result is not a certificate of exact constructions or survey accuracy.
pub fn evaluate_polygonal_layout(
    input: &PolygonLayoutInput,
) -> Result<PolygonSpatialAssessment, PolygonGeometryError> {
    validate_layout(input)?;

    let mut issues = Vec::new();

    for feature in &input.features {
        if !site_covers_ring(&input.site, &feature.envelope) {
            issues.push(PolygonIssue::FeatureOutsideSite {
                feature_id: feature.id.clone(),
            });
        }
    }

    for first_index in 0..input.features.len() {
        for second_index in (first_index + 1)..input.features.len() {
            let first = &input.features[first_index];
            let second = &input.features[second_index];
            if polygon_interiors_intersect(&first.envelope, &second.envelope) {
                let (first_feature_id, second_feature_id) = if first.id <= second.id {
                    (first.id.clone(), second.id.clone())
                } else {
                    (second.id.clone(), first.id.clone())
                };
                issues.push(PolygonIssue::FeatureOverlap {
                    first_feature_id,
                    second_feature_id,
                });
            }
        }
    }

    for feature in &input.features {
        for keep_out in &input.keep_outs {
            if polygon_interiors_intersect(&feature.envelope, &keep_out.envelope) {
                issues.push(PolygonIssue::KeepOutIntrusion {
                    feature_id: feature.id.clone(),
                    keep_out_id: keep_out.id.clone(),
                });
            }
        }
    }

    issues.sort();

    let evidence_failed = input.boundary_survey_review == GateState::Fail
        || input.obstacle_inventory_review == GateState::Fail;
    let evidence_unassessed = input.boundary_survey_review == GateState::Unassessed
        || input.obstacle_inventory_review == GateState::Unassessed;

    let state = if evidence_failed || !issues.is_empty() {
        PolygonSpatialState::Blocked
    } else if evidence_unassessed {
        PolygonSpatialState::Unassessed
    } else {
        PolygonSpatialState::Clear
    };

    Ok(PolygonSpatialAssessment {
        state,
        boundary_survey_review: input.boundary_survey_review,
        obstacle_inventory_review: input.obstacle_inventory_review,
        issues,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ring(points: &[(f64, f64)]) -> PolygonRing {
        PolygonRing {
            vertices: points
                .iter()
                .map(|(x, y)| MetricPoint {
                    x_m: *x,
                    y_m: *y,
                })
                .collect(),
        }
    }

    fn rectangle(x0: f64, y0: f64, x1: f64, y1: f64) -> PolygonRing {
        ring(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)])
    }

    fn l_site() -> PolygonalSite {
        PolygonalSite {
            components: vec![PolygonComponent {
                exterior: ring(&[
                    (0.0, 0.0),
                    (6.0, 0.0),
                    (6.0, 2.0),
                    (2.0, 2.0),
                    (2.0, 6.0),
                    (0.0, 6.0),
                    (0.0, 0.0),
                ]),
                holes: Vec::new(),
            }],
        }
    }

    fn input(site: PolygonalSite, features: Vec<PolygonFeature>) -> PolygonLayoutInput {
        PolygonLayoutInput {
            coordinate_frame_id: "surveyed-site-local-v1".to_owned(),
            site,
            boundary_survey_review: GateState::Pass,
            obstacle_inventory_review: GateState::Pass,
            features,
            keep_outs: Vec::new(),
        }
    }

    fn feature(id: &str, envelope: PolygonRing) -> PolygonFeature {
        PolygonFeature {
            id: id.to_owned(),
            envelope,
        }
    }

    #[test]
    fn concave_lot_accepts_feature_inside_one_lobe() {
        let result = evaluate_polygonal_layout(&input(
            l_site(),
            vec![feature("bed", rectangle(0.25, 0.25, 1.75, 1.75))],
        ))
        .expect("valid polygonal input");
        assert_eq!(result.state, PolygonSpatialState::Clear);
    }

    #[test]
    fn concave_notch_rejects_feature_with_edge_crossing_outside() {
        let site = l_site();
        let bridging = ring(&[
            (0.5, 0.5),
            (5.5, 0.5),
            (5.5, 1.5),
            (3.0, 1.5),
            (3.0, 5.5),
            (1.5, 5.5),
            (1.5, 3.0),
            (0.5, 3.0),
            (0.5, 0.5),
        ]);
        let result = evaluate_polygonal_layout(&input(
            site,
            vec![feature("bridge", bridging)],
        ))
        .expect("valid rings");
        assert_eq!(result.state, PolygonSpatialState::Blocked);
        assert_eq!(
            result.issues,
            vec![PolygonIssue::FeatureOutsideSite {
                feature_id: "bridge".to_owned(),
            }]
        );
    }

    #[test]
    fn parcel_hole_blocks_feature_inside_hole() {
        let site = PolygonalSite {
            components: vec![PolygonComponent {
                exterior: rectangle(0.0, 0.0, 10.0, 10.0),
                holes: vec![rectangle(4.0, 4.0, 6.0, 6.0)],
            }],
        };
        let result = evaluate_polygonal_layout(&input(
            site,
            vec![feature("bed", rectangle(4.25, 4.25, 5.75, 5.75))],
        ))
        .expect("valid parcel with hole");
        assert_eq!(result.state, PolygonSpatialState::Blocked);
    }

    #[test]
    fn parcel_hole_is_detected_when_completely_enclosed_by_feature() {
        let site = PolygonalSite {
            components: vec![PolygonComponent {
                exterior: rectangle(0.0, 0.0, 10.0, 10.0),
                holes: vec![rectangle(4.0, 4.0, 6.0, 6.0)],
            }],
        };
        let result = evaluate_polygonal_layout(&input(
            site,
            vec![feature("large-bed", rectangle(2.0, 2.0, 8.0, 8.0))],
        ))
        .expect("valid parcel with hole");
        assert_eq!(result.state, PolygonSpatialState::Blocked);
    }

    #[test]
    fn multipart_site_accepts_feature_inside_second_component() {
        let site = PolygonalSite {
            components: vec![
                PolygonComponent {
                    exterior: rectangle(0.0, 0.0, 4.0, 4.0),
                    holes: Vec::new(),
                },
                PolygonComponent {
                    exterior: rectangle(8.0, 0.0, 12.0, 4.0),
                    holes: Vec::new(),
                },
            ],
        };
        let result = evaluate_polygonal_layout(&input(
            site,
            vec![feature("bed", rectangle(9.0, 1.0, 11.0, 3.0))],
        ))
        .expect("disjoint multipart site");
        assert_eq!(result.state, PolygonSpatialState::Clear);
    }

    #[test]
    fn feature_cannot_bridge_disconnected_site_components() {
        let site = PolygonalSite {
            components: vec![
                PolygonComponent {
                    exterior: rectangle(0.0, 0.0, 4.0, 4.0),
                    holes: Vec::new(),
                },
                PolygonComponent {
                    exterior: rectangle(8.0, 0.0, 12.0, 4.0),
                    holes: Vec::new(),
                },
            ],
        };
        let result = evaluate_polygonal_layout(&input(
            site,
            vec![feature("bridge", rectangle(2.0, 1.0, 10.0, 3.0))],
        ))
        .expect("feature and site rings are valid");
        assert_eq!(result.state, PolygonSpatialState::Blocked);
    }

    #[test]
    fn feature_touching_site_boundary_is_covered() {
        let result = evaluate_polygonal_layout(&input(
            PolygonalSite {
                components: vec![PolygonComponent {
                    exterior: rectangle(0.0, 0.0, 10.0, 10.0),
                    holes: Vec::new(),
                }],
            },
            vec![feature("bed", rectangle(0.0, 0.0, 2.0, 2.0))],
        ))
        .expect("valid boundary contact");
        assert_eq!(result.state, PolygonSpatialState::Clear);
    }

    #[test]
    fn feature_overlap_is_blocked() {
        let result = evaluate_polygonal_layout(&input(
            PolygonalSite {
                components: vec![PolygonComponent {
                    exterior: rectangle(0.0, 0.0, 10.0, 10.0),
                    holes: Vec::new(),
                }],
            },
            vec![
                feature("a", rectangle(1.0, 1.0, 4.0, 4.0)),
                feature("b", rectangle(3.0, 3.0, 6.0, 6.0)),
            ],
        ))
        .expect("valid overlaps");
        assert_eq!(result.state, PolygonSpatialState::Blocked);
        assert_eq!(
            result.issues,
            vec![PolygonIssue::FeatureOverlap {
                first_feature_id: "a".to_owned(),
                second_feature_id: "b".to_owned(),
            }]
        );
    }

    #[test]
    fn equal_polygon_envelopes_are_blocked() {
        let same = rectangle(2.0, 2.0, 4.0, 4.0);
        let result = evaluate_polygonal_layout(&input(
            PolygonalSite {
                components: vec![PolygonComponent {
                    exterior: rectangle(0.0, 0.0, 10.0, 10.0),
                    holes: Vec::new(),
                }],
            },
            vec![feature("a", same.clone()), feature("b", same)],
        ))
        .expect("valid identical polygons");
        assert_eq!(result.state, PolygonSpatialState::Blocked);
    }

    #[test]
    fn adjacent_polygon_envelopes_may_share_an_edge() {
        let result = evaluate_polygonal_layout(&input(
            PolygonalSite {
                components: vec![PolygonComponent {
                    exterior: rectangle(0.0, 0.0, 10.0, 10.0),
                    holes: Vec::new(),
                }],
            },
            vec![
                feature("a", rectangle(1.0, 1.0, 3.0, 3.0)),
                feature("b", rectangle(3.0, 1.0, 5.0, 3.0)),
            ],
        ))
        .expect("valid edge contact");
        assert_eq!(result.state, PolygonSpatialState::Clear);
    }

    #[test]
    fn keep_out_intrusion_is_blocked() {
        let mut layout = input(
            PolygonalSite {
                components: vec![PolygonComponent {
                    exterior: rectangle(0.0, 0.0, 10.0, 10.0),
                    holes: Vec::new(),
                }],
            },
            vec![feature("bed", rectangle(1.0, 1.0, 4.0, 4.0))],
        );
        layout.keep_outs.push(feature("utility", rectangle(3.0, 3.0, 5.0, 5.0)));
        let result = evaluate_polygonal_layout(&layout).expect("valid keep-out");
        assert_eq!(result.state, PolygonSpatialState::Blocked);
        assert!(result.issues.contains(&PolygonIssue::KeepOutIntrusion {
            feature_id: "bed".to_owned(),
            keep_out_id: "utility".to_owned(),
        }));
    }

    #[test]
    fn unassessed_obstacle_inventory_never_returns_clear() {
        let mut layout = input(
            PolygonalSite {
                components: vec![PolygonComponent {
                    exterior: rectangle(0.0, 0.0, 10.0, 10.0),
                    holes: Vec::new(),
                }],
            },
            Vec::new(),
        );
        layout.obstacle_inventory_review = GateState::Unassessed;
        let result = evaluate_polygonal_layout(&layout).expect("valid empty layout");
        assert_eq!(result.state, PolygonSpatialState::Unassessed);
    }

    #[test]
    fn self_intersecting_site_ring_is_rejected() {
        let site = PolygonalSite {
            components: vec![PolygonComponent {
                exterior: ring(&[
                    (0.0, 0.0),
                    (4.0, 4.0),
                    (0.0, 4.0),
                    (4.0, 0.0),
                    (0.0, 0.0),
                ]),
                holes: Vec::new(),
            }],
        };
        assert_eq!(
            evaluate_polygonal_layout(&input(site, Vec::new())),
            Err(PolygonGeometryError::SelfIntersectingRing)
        );
    }

    #[test]
    fn hole_outside_exterior_is_rejected() {
        let site = PolygonalSite {
            components: vec![PolygonComponent {
                exterior: rectangle(0.0, 0.0, 10.0, 10.0),
                holes: vec![rectangle(11.0, 11.0, 12.0, 12.0)],
            }],
        };
        assert_eq!(
            evaluate_polygonal_layout(&input(site, Vec::new())),
            Err(PolygonGeometryError::HoleOutsideShell)
        );
    }

    #[test]
    fn duplicate_ids_are_rejected_across_features_and_keepouts() {
        let mut layout = input(
            PolygonalSite {
                components: vec![PolygonComponent {
                    exterior: rectangle(0.0, 0.0, 10.0, 10.0),
                    holes: Vec::new(),
                }],
            },
            vec![feature("same", rectangle(1.0, 1.0, 2.0, 2.0))],
        );
        layout.keep_outs.push(feature("same", rectangle(5.0, 5.0, 6.0, 6.0)));
        assert_eq!(
            evaluate_polygonal_layout(&layout),
            Err(PolygonGeometryError::DuplicateFeatureId("same".to_owned()))
        );
    }

    #[test]
    fn ring_requires_explicit_closure() {
        let site = PolygonalSite {
            components: vec![PolygonComponent {
                exterior: ring(&[(0.0, 0.0), (5.0, 0.0), (5.0, 5.0), (0.0, 5.0)]),
                holes: Vec::new(),
            }],
        };
        assert_eq!(
            evaluate_polygonal_layout(&input(site, Vec::new())),
            Err(PolygonGeometryError::RingNotClosed)
        );
    }

    #[test]
    fn non_finite_coordinate_is_rejected() {
        let site = PolygonalSite {
            components: vec![PolygonComponent {
                exterior: ring(&[
                    (0.0, 0.0),
                    (f64::NAN, 0.0),
                    (1.0, 1.0),
                    (0.0, 0.0),
                ]),
                holes: Vec::new(),
            }],
        };
        assert_eq!(
            evaluate_polygonal_layout(&input(site, Vec::new())),
            Err(PolygonGeometryError::NonFiniteCoordinate)
        );
    }
}
