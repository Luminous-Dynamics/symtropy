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
    InvalidSolarAltitude,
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


/// Returns whether the sun's center clears the courtyard walls at the center
/// of the floor for one supplied solar position.
///
/// Azimuth is degrees clockwise from north (0° north, 90° east).
/// Altitude is degrees above the horizon and must be in [0°, 90°].
/// This function does not calculate the solar position; it only tests
/// geometric occlusion for the supplied position.
pub fn rectangular_court_center_sun_visible(
    width: f64,
    length: f64,
    wall_height: f64,
    solar_altitude_degrees: f64,
    solar_azimuth_degrees: f64,
) -> Result<bool, CourtGeometryError> {
    if !width.is_finite()
        || !length.is_finite()
        || !wall_height.is_finite()
        || !solar_altitude_degrees.is_finite()
        || !solar_azimuth_degrees.is_finite()
    {
        return Err(CourtGeometryError::NonFiniteInput);
    }
    if width <= 0.0 || length <= 0.0 {
        return Err(CourtGeometryError::NonPositivePlanDimension);
    }
    if wall_height < 0.0 {
        return Err(CourtGeometryError::NegativeWallHeight);
    }
    if !(0.0..=90.0).contains(&solar_altitude_degrees) {
        return Err(CourtGeometryError::InvalidSolarAltitude);
    }
    if solar_altitude_degrees == 0.0 {
        return Ok(false);
    }
    if wall_height == 0.0 {
        return Ok(true);
    }

    let azimuth = solar_azimuth_degrees.to_radians();
    let east_component = azimuth.sin().abs();
    let north_component = azimuth.cos().abs();
    let half_width = width * 0.5;
    let half_length = length * 0.5;

    let distance_to_east_west_wall = if east_component == 0.0 {
        f64::INFINITY
    } else {
        half_width / east_component
    };
    let distance_to_north_south_wall = if north_component == 0.0 {
        f64::INFINITY
    } else {
        half_length / north_component
    };
    let distance_to_first_wall =
        distance_to_east_west_wall.min(distance_to_north_south_wall);

    let wall_horizon_degrees = wall_height
        .atan2(distance_to_first_wall)
        .to_degrees();
    Ok(solar_altitude_degrees >= wall_horizon_degrees)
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
    fn direct_sun_is_blocked_below_wall_horizon() {
        assert_eq!(
            rectangular_court_center_sun_visible(10.0, 10.0, 5.0, 44.9, 0.0),
            Ok(false)
        );
        assert_eq!(
            rectangular_court_center_sun_visible(10.0, 10.0, 5.0, 45.1, 0.0),
            Ok(true)
        );
    }

    #[test]
    fn rectangular_court_has_directional_horizon() {
        // North/south ray crosses the 20 m dimension; east/west crosses 10 m.
        assert_eq!(
            rectangular_court_center_sun_visible(10.0, 20.0, 5.0, 27.0, 0.0),
            Ok(true)
        );
        assert_eq!(
            rectangular_court_center_sun_visible(10.0, 20.0, 5.0, 27.0, 90.0),
            Ok(false)
        );
    }

    #[test]
    fn zero_wall_height_admits_above_horizon_sun_only() {
        assert_eq!(
            rectangular_court_center_sun_visible(10.0, 20.0, 0.0, 10.0, 180.0),
            Ok(true)
        );
        assert_eq!(
            rectangular_court_center_sun_visible(10.0, 20.0, 0.0, 0.0, 180.0),
            Ok(false)
        );
    }

    #[test]
    fn rejects_invalid_solar_altitude() {
        assert_eq!(
            rectangular_court_center_sun_visible(10.0, 20.0, 5.0, 91.0, 0.0),
            Err(CourtGeometryError::InvalidSolarAltitude)
        );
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
