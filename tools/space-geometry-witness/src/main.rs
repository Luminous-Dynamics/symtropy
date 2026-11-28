#![forbid(unsafe_code)]

use nalgebra::{Matrix3, Vector3};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{env, fs, process};

const MAX_POINTS: usize = 100_000;
const ROTATION_TOLERANCE: f64 = 1e-6;
const MIN_DEPTH_METRES: f64 = 1e-9;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Input {
    schema_version: u32,
    episode_id: String,
    source_evidence_id: String,
    target_geometry_revision: String,
    calibration_revision: String,
    pose_hypothesis_revision: String,
    correspondence_set_id: String,
    camera: Camera,
    world_to_camera: WorldToCamera,
    points: Vec<Correspondence>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Camera {
    image_width_px: u32,
    image_height_px: u32,
    fx: f64,
    fy: f64,
    cx: f64,
    cy: f64,
    distortion_model: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct WorldToCamera {
    rotation_row_major: [f64; 9],
    translation_metres: [f64; 3],
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Correspondence {
    landmark_id: String,
    target_xyz_metres: [f64; 3],
    observed_uv_pixels: [f64; 2],
    information_weight: f64,
}

#[derive(Debug, Serialize)]
struct PointResult {
    landmark_id: String,
    camera_xyz_metres: [f64; 3],
    predicted_uv_pixels: [f64; 2],
    residual_uv_pixels: [f64; 2],
    jacobian_u: [f64; 6],
    jacobian_v: [f64; 6],
    information_weight: f64,
}

#[derive(Debug, Serialize)]
struct ScorerRows {
    episode_id: String,
    jacobian: Vec<[f64; 6]>,
    weights: Vec<f64>,
}

#[derive(Debug, Serialize)]
struct Report {
    schema_version: u32,
    episode_id: String,
    input_sha256: String,
    source_evidence_id: String,
    target_geometry_revision: String,
    calibration_revision: String,
    pose_hypothesis_revision: String,
    correspondence_set_id: String,
    measurement_model: String,
    perturbation_convention: String,
    state_column_order: String,
    scorer_rows: ScorerRows,
    point_results: Vec<PointResult>,
}

fn fail(message: &str) -> ! {
    eprintln!("space-geometry-witness: {message}");
    process::exit(2);
}

fn finite(values: &[f64]) -> bool {
    values.iter().all(|value| value.is_finite())
}

fn nonempty(value: &str) -> bool {
    !value.trim().is_empty()
}

fn evaluate(input: Input, input_bytes: &[u8]) -> Result<Report, String> {
    if input.schema_version != 1 {
        return Err("schema_version must equal 1".into());
    }
    for (name, value) in [
        ("episode_id", input.episode_id.as_str()),
        ("source_evidence_id", input.source_evidence_id.as_str()),
        ("target_geometry_revision", input.target_geometry_revision.as_str()),
        ("calibration_revision", input.calibration_revision.as_str()),
        ("pose_hypothesis_revision", input.pose_hypothesis_revision.as_str()),
        ("correspondence_set_id", input.correspondence_set_id.as_str()),
    ] {
        if !nonempty(value) {
            return Err(format!("{name} must be non-empty"));
        }
    }
    if input.points.is_empty() || input.points.len() > MAX_POINTS {
        return Err(format!("points must contain 1..={MAX_POINTS} correspondences"));
    }

    let camera = &input.camera;
    if camera.image_width_px == 0 || camera.image_height_px == 0 {
        return Err("camera image dimensions must be positive".into());
    }
    if !finite(&[camera.fx, camera.fy, camera.cx, camera.cy])
        || camera.fx <= 0.0
        || camera.fy <= 0.0
        || camera.cx < 0.0
        || camera.cy < 0.0
        || camera.cx >= f64::from(camera.image_width_px)
        || camera.cy >= f64::from(camera.image_height_px)
    {
        return Err("camera intrinsics must be finite, positive and inside the image".into());
    }
    if camera.distortion_model != "none" {
        return Err("v0.1 supports only distortion_model=none".into());
    }
    if !finite(&input.world_to_camera.rotation_row_major)
        || !finite(&input.world_to_camera.translation_metres)
    {
        return Err("world_to_camera transform must be finite".into());
    }

    let rotation = Matrix3::from_row_slice(&input.world_to_camera.rotation_row_major);
    let orthogonality = rotation.transpose() * rotation;
    for row in 0..3 {
        for col in 0..3 {
            let expected = if row == col { 1.0 } else { 0.0 };
            if (orthogonality[(row, col)] - expected).abs() > ROTATION_TOLERANCE {
                return Err("world_to_camera rotation is not orthonormal within tolerance".into());
            }
        }
    }
    if (rotation.determinant() - 1.0).abs() > ROTATION_TOLERANCE {
        return Err("world_to_camera rotation determinant must be +1".into());
    }

    let translation = Vector3::new(
        input.world_to_camera.translation_metres[0],
        input.world_to_camera.translation_metres[1],
        input.world_to_camera.translation_metres[2],
    );
    let mut seen = std::collections::BTreeSet::new();
    let mut jacobian = Vec::with_capacity(input.points.len() * 2);
    let mut weights = Vec::with_capacity(input.points.len() * 2);
    let mut point_results = Vec::with_capacity(input.points.len());

    for point in input.points {
        if !nonempty(&point.landmark_id) || !seen.insert(point.landmark_id.clone()) {
            return Err("landmark IDs must be non-empty and unique within the correspondence set".into());
        }
        if !finite(&point.target_xyz_metres)
            || !finite(&point.observed_uv_pixels)
            || !point.information_weight.is_finite()
            || point.information_weight <= 0.0
        {
            return Err(format!("{}: point/pixel values must be finite and weight positive", point.landmark_id));
        }
        let observed_u = point.observed_uv_pixels[0];
        let observed_v = point.observed_uv_pixels[1];
        if observed_u < 0.0
            || observed_v < 0.0
            || observed_u >= f64::from(camera.image_width_px)
            || observed_v >= f64::from(camera.image_height_px)
        {
            return Err(format!("{}: observed pixel is outside the declared image bounds", point.landmark_id));
        }

        let target = Vector3::new(
            point.target_xyz_metres[0],
            point.target_xyz_metres[1],
            point.target_xyz_metres[2],
        );
        let camera_point = rotation * target + translation;
        let x = camera_point.x;
        let y = camera_point.y;
        let z = camera_point.z;
        if !finite(&[x, y, z]) || z <= MIN_DEPTH_METRES {
            return Err(format!("{}: point is non-finite or behind the camera", point.landmark_id));
        }

        let predicted_u = camera.fx * x / z + camera.cx;
        let predicted_v = camera.fy * y / z + camera.cy;
        let inverse_z = 1.0 / z;
        let inverse_z_squared = inverse_z * inverse_z;
        let normalized_x_squared = x * x * inverse_z_squared;
        let normalized_y_squared = y * y * inverse_z_squared;

        // Left-multiplicative camera-frame perturbation:
        // dp/d[v,w] = [I | -[p_camera]x], columns [vx, vy, vz, wx, wy, wz].
        let row_u = [
            camera.fx * inverse_z,
            0.0,
            -camera.fx * x * inverse_z_squared,
            -camera.fx * x * y * inverse_z_squared,
            camera.fx * (1.0 + normalized_x_squared),
            -camera.fx * y * inverse_z,
        ];
        let row_v = [
            0.0,
            camera.fy * inverse_z,
            -camera.fy * y * inverse_z_squared,
            -camera.fy * (1.0 + normalized_y_squared),
            camera.fy * x * y * inverse_z_squared,
            camera.fy * x * inverse_z,
        ];
        if !finite(&row_u) || !finite(&row_v) || !finite(&[predicted_u, predicted_v]) {
            return Err(format!("{}: projection or Jacobian overflowed", point.landmark_id));
        }

        jacobian.push(row_u);
        jacobian.push(row_v);
        weights.push(point.information_weight);
        weights.push(point.information_weight);
        point_results.push(PointResult {
            landmark_id: point.landmark_id,
            camera_xyz_metres: [x, y, z],
            predicted_uv_pixels: [predicted_u, predicted_v],
            residual_uv_pixels: [predicted_u - observed_u, predicted_v - observed_v],
            jacobian_u: row_u,
            jacobian_v: row_v,
            information_weight: point.information_weight,
        });
    }

    let digest = Sha256::digest(input_bytes);
    let episode_id = input.episode_id.clone();
    Ok(Report {
        schema_version: 1,
        episode_id: episode_id.clone(),
        input_sha256: format!("{digest:x}"),
        source_evidence_id: input.source_evidence_id,
        target_geometry_revision: input.target_geometry_revision,
        calibration_revision: input.calibration_revision,
        pose_hypothesis_revision: input.pose_hypothesis_revision,
        correspondence_set_id: input.correspondence_set_id,
        measurement_model: "pinhole_camera_zero_distortion_v0_1".into(),
        perturbation_convention: "left_multiplicative_camera_frame_se3".into(),
        state_column_order: "[vx, vy, vz, wx, wy, wz]".into(),
        scorer_rows: ScorerRows {
            episode_id,
            jacobian,
            weights,
        },
        point_results,
    })
}

fn main() {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| fail("usage: space-geometry-witness <input.json>"));
    let bytes = fs::read(&path)
        .unwrap_or_else(|error| fail(&format!("cannot read {path}: {error}")));
    let input: Input = serde_json::from_slice(&bytes)
        .unwrap_or_else(|error| fail(&format!("invalid input: {error}")));
    let report = evaluate(input, &bytes).unwrap_or_else(|error| fail(&error));
    println!(
        "{}",
        serde_json::to_string_pretty(&report).unwrap_or_else(|error| fail(&error))
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use nalgebra::UnitQuaternion;

    fn sample(point: [f64; 3]) -> Input {
        Input {
            schema_version: 1,
            episode_id: "geometry-known-answer".into(),
            source_evidence_id: "synthetic-fixture:geometry-known-answer-v0.1".into(),
            target_geometry_revision: "fixture-geometry-r1".into(),
            calibration_revision: "fixture-camera-r1".into(),
            pose_hypothesis_revision: "fixture-pose-r1".into(),
            correspondence_set_id: "fixture-correspondence-r1".into(),
            camera: Camera {
                image_width_px: 1024,
                image_height_px: 1024,
                fx: 800.0,
                fy: 800.0,
                cx: 512.0,
                cy: 512.0,
                distortion_model: "none".into(),
            },
            world_to_camera: WorldToCamera {
                rotation_row_major: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
                translation_metres: [0.0, 0.0, 10.0],
            },
            points: vec![Correspondence {
                landmark_id: "origin".into(),
                target_xyz_metres: point,
                observed_uv_pixels: [512.0, 512.0],
                information_weight: 1.0,
            }],
        }
    }

    #[test]
    fn known_answer_centered_landmark() {
        let input = sample([0.0, 0.0, 0.0]);
        let bytes = serde_json::to_vec(&input).unwrap();
        let report = evaluate(input, &bytes).unwrap();
        let point = &report.point_results[0];
        assert_eq!(point.camera_xyz_metres, [0.0, 0.0, 10.0]);
        assert_eq!(point.predicted_uv_pixels, [512.0, 512.0]);
        assert_eq!(point.jacobian_u, [80.0, 0.0, 0.0, 0.0, 800.0, 0.0]);
        assert_eq!(point.jacobian_v, [0.0, 80.0, 0.0, -800.0, 0.0, 0.0]);
        assert_eq!(report.scorer_rows.jacobian.len(), 2);
        assert_eq!(report.scorer_rows.weights, vec![1.0, 1.0]);
        assert_eq!(report.input_sha256.len(), 64);
    }

    #[test]
    fn analytic_jacobian_matches_central_finite_differences() {
        let point = Vector3::new(0.7, -0.4, 8.0);
        let input = sample([0.7, -0.4, -2.0]);
        let bytes = serde_json::to_vec(&input).unwrap();
        let report = evaluate(input, &bytes).unwrap();
        let row_u = report.point_results[0].jacobian_u;
        let row_v = report.point_results[0].jacobian_v;
        let epsilon = 1e-6;

        for axis in 0..6 {
            let mut translation = Vector3::zeros();
            let mut rotation = Vector3::zeros();
            if axis < 3 {
                translation[axis] = epsilon;
            } else {
                rotation[axis - 3] = epsilon;
            }
            let positive = UnitQuaternion::from_scaled_axis(rotation)
                .transform_vector(&point)
                + translation;

            let mut translation = Vector3::zeros();
            let mut rotation = Vector3::zeros();
            if axis < 3 {
                translation[axis] = -epsilon;
            } else {
                rotation[axis - 3] = -epsilon;
            }
            let negative = UnitQuaternion::from_scaled_axis(rotation)
                .transform_vector(&point)
                + translation;

            let project = |p: &Vector3<f64>| {
                [800.0 * p.x / p.z + 512.0, 800.0 * p.y / p.z + 512.0]
            };
            let plus = project(&positive);
            let minus = project(&negative);
            let numeric_u = (plus[0] - minus[0]) / (2.0 * epsilon);
            let numeric_v = (plus[1] - minus[1]) / (2.0 * epsilon);
            assert!((numeric_u - row_u[axis]).abs() < 2e-6);
            assert!((numeric_v - row_v[axis]).abs() < 2e-6);
        }
    }

    #[test]
    fn rejects_non_rotation_transform() {
        let mut input = sample([0.0, 0.0, 0.0]);
        input.world_to_camera.rotation_row_major[0] = 2.0;
        let bytes = serde_json::to_vec(&input).unwrap();
        assert!(evaluate(input, &bytes).is_err());
    }

    #[test]
    fn rejects_duplicate_correspondence_ids() {
        let mut input = sample([0.0, 0.0, 0.0]);
        let duplicate = Correspondence {
            landmark_id: "origin".into(),
            target_xyz_metres: [1.0, 0.0, 0.0],
            observed_uv_pixels: [592.0, 512.0],
            information_weight: 1.0,
        };
        input.points.push(duplicate);
        let bytes = serde_json::to_vec(&input).unwrap();
        assert!(evaluate(input, &bytes).is_err());
    }

    #[test]
    fn rejects_points_behind_camera() {
        let mut input = sample([0.0, 0.0, 0.0]);
        input.world_to_camera.translation_metres[2] = -10.0;
        let bytes = serde_json::to_vec(&input).unwrap();
        assert!(evaluate(input, &bytes).is_err());
    }
}
