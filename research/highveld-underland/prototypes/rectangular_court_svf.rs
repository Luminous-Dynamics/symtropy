//! Research prototype: center-point sky-view factor for a rectangular courtyard.
//!
//! Scope: unobstructed sky visible from the center of a horizontal courtyard
//! floor, bounded by four opaque vertical walls of equal height.
//!
//! This is a geometric screening metric only. It is NOT sDA, ASE, annual
//! daylight simulation, direct-sun duration, glare, plant-growth suitability,
//! or a substitute for Radiance / an IES LM-83-23-compatible workflow.
//!
//! Run standalone with:
//!   rustc --edition=2024 --test rectangular_court_svf.rs -o /tmp/court-svf-tests
//!   /tmp/court-svf-tests

use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CourtGeometryError {
    NonFiniteInput,
    NonPositivePlanDimension,
    NegativeWallHeight,
    ResultOutOfRange,
}

/// Returns the diffuse-sky view factor at the center of a rectangular court.
///
/// Width, length, and wall_height must use the same positive unit.
/// Width and length must be strictly positive; wall height may be zero.
///
/// Assumptions:
/// - centered observation point on a horizontal floor;
/// - four opaque, vertical, equal-height walls;
/// - no roof, overhangs, external obstructions, or reflected interreflection;
/// - isotropic diffuse sky for the interpretation as a diffuse-sky factor.
///
/// The result is dimensionless and lies in [0, 1].
pub fn rectangular_court_center_svf(
    width: f64,
    length: f64,
    wall_height: f64,
) -> Result<f64, CourtGeometryError> {
    if !width.is_finite() || !length.is_finite() || !wall_height.is_finite() {
        return Err(CourtGeometryError::NonFiniteInput);
    }
    if width <= 0.0 || length <= 0.0 {
        return Err(CourtGeometryError::NonPositivePlanDimension);
    }
    if wall_height < 0.0 {
        return Err(CourtGeometryError::NegativeWallHeight);
    }
    if wall_height == 0.0 {
        return Ok(1.0);
    }

    let a = width * 0.5;
    let b = length * 0.5;
    let qa = a.hypot(wall_height);
    let qb = b.hypot(wall_height);

    // Closed-form quadrant integral of r(phi)^2 / (r(phi)^2 + H^2),
    // where r(phi) is the first horizontal ray intersection with a court wall.
    let quadrant_integral =
        (a / qa) * (b / qa).atan() + (b / qb) * (a / qb).atan();
    let value = 2.0 * quadrant_integral / PI;

    if !value.is_finite() || !(0.0..=1.0).contains(&value) {
        return Err(CourtGeometryError::ResultOutOfRange);
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "actual {actual:.15}, expected {expected:.15}, tolerance {tolerance}"
        );
    }

    // Independent numerical reference: midpoint quadrature over azimuth.
    // This intentionally does not use the closed-form atan expression.
    fn midpoint_reference(width: f64, length: f64, height: f64, samples: usize) -> f64 {
        if height == 0.0 {
            return 1.0;
        }
        let a = width * 0.5;
        let b = length * 0.5;
        let step = 2.0 * PI / samples as f64;
        let mut sum = 0.0;
        for index in 0..samples {
            let phi = (index as f64 + 0.5) * step;
            let cos_phi = phi.cos().abs();
            let sin_phi = phi.sin().abs();
            let to_x_wall = if cos_phi == 0.0 { f64::INFINITY } else { a / cos_phi };
            let to_y_wall = if sin_phi == 0.0 { f64::INFINITY } else { b / sin_phi };
            let radius = to_x_wall.min(to_y_wall);
            sum += radius * radius / (radius * radius + height * height);
        }
        sum / samples as f64
    }

    #[test]
    fn open_top_with_zero_wall_height_has_full_sky_view() {
        assert_eq!(rectangular_court_center_svf(10.0, 20.0, 0.0), Ok(1.0));
    }

    #[test]
    fn golden_square_court_cases() {
        close(
            rectangular_court_center_svf(10.0, 10.0, 5.0).unwrap(),
            0.5541264239795719,
            1e-12,
        );
        close(
            rectangular_court_center_svf(10.0, 10.0, 10.0).unwrap(),
            0.2394564704607735,
            1e-12,
        );
    }

    #[test]
    fn golden_rectangular_court_cases() {
        close(
            rectangular_court_center_svf(10.0, 20.0, 5.0).unwrap(),
            0.669500039657535,
            1e-12,
        );
        close(
            rectangular_court_center_svf(10.0, 20.0, 10.0).unwrap(),
            0.3607374822461599,
            1e-12,
        );
    }

    #[test]
    fn closed_form_matches_independent_azimuth_quadrature() {
        for (width, length, height) in [
            (4.0, 7.0, 1.0),
            (10.0, 10.0, 5.0),
            (10.0, 20.0, 5.0),
            (20.0, 10.0, 10.0),
            (30.0, 45.0, 18.0),
        ] {
            let exact = rectangular_court_center_svf(width, length, height).unwrap();
            let numeric = midpoint_reference(width, length, height, 200_000);
            close(exact, numeric, 2e-9);
        }
    }

    #[test]
    fn increasing_wall_height_reduces_sky_view() {
        let shallow = rectangular_court_center_svf(12.0, 20.0, 3.0).unwrap();
        let medium = rectangular_court_center_svf(12.0, 20.0, 6.0).unwrap();
        let deep = rectangular_court_center_svf(12.0, 20.0, 12.0).unwrap();
        assert!(shallow > medium && medium > deep);
    }

    #[test]
    fn swapping_width_and_length_preserves_result() {
        let ab = rectangular_court_center_svf(10.0, 20.0, 7.0).unwrap();
        let ba = rectangular_court_center_svf(20.0, 10.0, 7.0).unwrap();
        close(ab, ba, 1e-14);
    }

    #[test]
    fn uniform_scaling_preserves_dimensionless_result() {
        let original = rectangular_court_center_svf(10.0, 20.0, 7.0).unwrap();
        let scaled = rectangular_court_center_svf(100.0, 200.0, 70.0).unwrap();
        close(original, scaled, 1e-14);
    }

    #[test]
    fn rejects_invalid_inputs() {
        assert_eq!(
            rectangular_court_center_svf(f64::NAN, 10.0, 2.0),
            Err(CourtGeometryError::NonFiniteInput)
        );
        assert_eq!(
            rectangular_court_center_svf(0.0, 10.0, 2.0),
            Err(CourtGeometryError::NonPositivePlanDimension)
        );
        assert_eq!(
            rectangular_court_center_svf(10.0, -1.0, 2.0),
            Err(CourtGeometryError::NonPositivePlanDimension)
        );
        assert_eq!(
            rectangular_court_center_svf(10.0, 10.0, -1.0),
            Err(CourtGeometryError::NegativeWallHeight)
        );
    }
}
