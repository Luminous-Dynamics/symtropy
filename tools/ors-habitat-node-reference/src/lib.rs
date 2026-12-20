//! Bounded Earth-fixed orbital habitat-node kinematics and static payload loads.
//! This crate does not solve orbital-ring equilibrium or electromagnetic support.
#![forbid(unsafe_code)]

use std::f64::consts::PI;

pub const EARTH_EQUATORIAL_RADIUS_M: f64 = 6_378_137.0;
pub const EARTH_MU_M3_S2: f64 = 3.986_004_418e14;
pub const EARTH_ROTATION_RAD_S: f64 = 7.292_115_0e-5;
pub const STANDARD_GRAVITY_M_S2: f64 = 9.806_65;
pub const MODEL_ID: &str = "SPHERICAL_POINT_MASS_WGS84_EQ_RADIUS_EARTH_ROTATION_V0_1";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InputError {
    NonFinite,
    NegativeAltitude,
    LatitudeOutOfRange,
    NegativeMass,
    ElevationOutOfRange,
    EmptyPayloadId,
    DuplicatePayloadId,
    EmptyBasisId,
    BasisMismatch,
    EpochMismatch,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NodeInput {
    pub altitude_m: f64,
    pub geocentric_latitude_deg: f64,
    pub payload_mass_kg: f64,
    pub minimum_elevation_deg: f64,
    /// TAI nanoseconds at which the local ENU basis is defined.
    pub epoch_tai_ns: i64,
    /// Stable caller-defined identity for the local geocentric ENU basis.
    pub local_basis_id: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NodeResult {
    pub model_id: &'static str,
    pub epoch_tai_ns: i64,
    pub local_basis_id: String,
    pub radius_m: f64,
    pub gravitational_acceleration_m_s2: f64,
    pub centrifugal_enu_m_s2: [f64; 3],
    pub apparent_acceleration_enu_m_s2: [f64; 3],
    pub apparent_gravity_m_s2: f64,
    pub apparent_gravity_g: f64,
    pub support_force_on_payload_enu_n: [f64; 3],
    pub payload_reaction_on_node_enu_n: [f64; 3],
    pub earth_fixed_velocity_enu_m_s: [f64; 3],
    pub circular_orbit_speed_m_s: f64,
    pub horizon_central_angle_rad: f64,
    pub ground_arc_distance_m: f64,
    pub slant_range_m: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct VelocityInput {
    pub epoch_tai_ns: i64,
    pub local_basis_id: String,
    pub velocity_enu_m_s: [f64; 3],
}

#[derive(Clone, Debug, PartialEq)]
pub struct PayloadItem {
    pub payload_id: String,
    pub mass_kg: f64,
    /// Local East, North, Up offset from the node reference point (m).
    pub offset_from_node_enu_m: [f64; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AggregateLoad {
    pub total_mass_kg: f64,
    pub payload_count: usize,
    pub reaction_force_on_node_enu_n: [f64; 3],
    pub moment_about_node_origin_enu_nm: [f64; 3],
}

fn finite(value: f64) -> bool {
    value.is_finite()
}

pub fn norm3(vector: [f64; 3]) -> f64 {
    vector[0].hypot(vector[1]).hypot(vector[2])
}

/// Evaluate an Earth-fixed kinematic boundary using a spherical point-mass Earth
/// with rigid rotation. Latitude is geocentric; vector components use local ENU.
pub fn evaluate_node(input: NodeInput) -> Result<NodeResult, InputError> {
    let raw = [
        input.altitude_m,
        input.geocentric_latitude_deg,
        input.payload_mass_kg,
        input.minimum_elevation_deg,
    ];
    if raw.iter().any(|value| !finite(*value)) {
        return Err(InputError::NonFinite);
    }
    if input.local_basis_id.is_empty() || input.local_basis_id.trim() != input.local_basis_id.as_str() {
        return Err(InputError::EmptyBasisId);
    }
    if input.altitude_m < 0.0 {
        return Err(InputError::NegativeAltitude);
    }
    if !(-90.0..=90.0).contains(&input.geocentric_latitude_deg) {
        return Err(InputError::LatitudeOutOfRange);
    }
    if input.payload_mass_kg < 0.0 {
        return Err(InputError::NegativeMass);
    }
    if !(0.0..=90.0).contains(&input.minimum_elevation_deg) {
        return Err(InputError::ElevationOutOfRange);
    }

    let radius = EARTH_EQUATORIAL_RADIUS_M + input.altitude_m;
    let latitude = input.geocentric_latitude_deg * PI / 180.0;
    let elevation = input.minimum_elevation_deg * PI / 180.0;
    let (sin_latitude, cos_latitude) = (latitude.sin(), latitude.cos());
    let gravity = EARTH_MU_M3_S2 / (radius * radius);
    let omega_squared_radius = EARTH_ROTATION_RAD_S.powi(2) * radius;

    let centrifugal = [
        0.0,
        -omega_squared_radius * sin_latitude * cos_latitude,
        omega_squared_radius * cos_latitude * cos_latitude,
    ];
    let apparent = [0.0, centrifugal[1], -gravity + centrifugal[2]];
    let apparent_gravity = norm3(apparent);
    let mass = input.payload_mass_kg;
    let support = [
        -mass * apparent[0],
        -mass * apparent[1],
        -mass * apparent[2],
    ];
    let reaction = [
        mass * apparent[0],
        mass * apparent[1],
        mass * apparent[2],
    ];

    let platform_east_speed = EARTH_ROTATION_RAD_S * radius * cos_latitude;
    let circular_speed = (EARTH_MU_M3_S2 / radius).sqrt();
    let cos_argument = (EARTH_EQUATORIAL_RADIUS_M / radius) * elevation.cos();
    let central_angle = cos_argument.acos() - elevation;
    let ground_arc = EARTH_EQUATORIAL_RADIUS_M * central_angle;
    let slant_squared = radius * radius
        + EARTH_EQUATORIAL_RADIUS_M.powi(2)
        - 2.0 * radius * EARTH_EQUATORIAL_RADIUS_M * central_angle.cos();
    if !finite(slant_squared) {
        return Err(InputError::NonFinite);
    }
    let slant_range = slant_squared.max(0.0).sqrt();

    let result = NodeResult {
        model_id: MODEL_ID,
        epoch_tai_ns: input.epoch_tai_ns,
        local_basis_id: input.local_basis_id.clone(),
        radius_m: radius,
        gravitational_acceleration_m_s2: gravity,
        centrifugal_enu_m_s2: centrifugal,
        apparent_acceleration_enu_m_s2: apparent,
        apparent_gravity_m_s2: apparent_gravity,
        apparent_gravity_g: apparent_gravity / STANDARD_GRAVITY_M_S2,
        support_force_on_payload_enu_n: support,
        payload_reaction_on_node_enu_n: reaction,
        earth_fixed_velocity_enu_m_s: [platform_east_speed, 0.0, 0.0],
        circular_orbit_speed_m_s: circular_speed,
        horizon_central_angle_rad: central_angle,
        ground_arc_distance_m: ground_arc,
        slant_range_m: slant_range,
    };
    let derived = [
        result.radius_m,
        result.gravitational_acceleration_m_s2,
        result.centrifugal_enu_m_s2[0],
        result.centrifugal_enu_m_s2[1],
        result.centrifugal_enu_m_s2[2],
        result.apparent_acceleration_enu_m_s2[0],
        result.apparent_acceleration_enu_m_s2[1],
        result.apparent_acceleration_enu_m_s2[2],
        result.apparent_gravity_m_s2,
        result.apparent_gravity_g,
        result.support_force_on_payload_enu_n[0],
        result.support_force_on_payload_enu_n[1],
        result.support_force_on_payload_enu_n[2],
        result.payload_reaction_on_node_enu_n[0],
        result.payload_reaction_on_node_enu_n[1],
        result.payload_reaction_on_node_enu_n[2],
        result.earth_fixed_velocity_enu_m_s[0],
        result.circular_orbit_speed_m_s,
        result.horizon_central_angle_rad,
        result.ground_arc_distance_m,
        result.slant_range_m,
    ];
    if derived.iter().any(|value| !finite(*value)) {
        return Err(InputError::NonFinite);
    }
    Ok(result)
}

/// Return object-minus-node inertial velocity in one local ENU basis and epoch.
/// Relative velocity is valid only when the supplied object velocity has already
/// been transformed into the node's local ENU basis at the exact same TAI epoch.
/// This function checks identity metadata; it does not perform Earth-orientation transforms.
pub fn relative_velocity_enu_m_s(
    object_velocity: &VelocityInput,
    node: &NodeResult,
) -> Result<[f64; 3], InputError> {
    if object_velocity.local_basis_id.is_empty()
        || object_velocity.local_basis_id.trim() != object_velocity.local_basis_id.as_str()
    {
        return Err(InputError::EmptyBasisId);
    }
    if object_velocity.epoch_tai_ns != node.epoch_tai_ns {
        return Err(InputError::EpochMismatch);
    }
    if object_velocity.local_basis_id != node.local_basis_id {
        return Err(InputError::BasisMismatch);
    }
    if object_velocity.velocity_enu_m_s.iter().any(|value| !finite(*value))
        || node
            .earth_fixed_velocity_enu_m_s
            .iter()
            .any(|value| !finite(*value))
    {
        return Err(InputError::NonFinite);
    }
    let relative = [
        object_velocity.velocity_enu_m_s[0] - node.earth_fixed_velocity_enu_m_s[0],
        object_velocity.velocity_enu_m_s[1] - node.earth_fixed_velocity_enu_m_s[1],
        object_velocity.velocity_enu_m_s[2] - node.earth_fixed_velocity_enu_m_s[2],
    ];
    if relative.iter().any(|value| !finite(*value)) {
        return Err(InputError::NonFinite);
    }
    Ok(relative)
}

/// Aggregate static point-payload reactions and moments using a small-node
/// constant-acceleration approximation. This is not flexible structural analysis
/// or the advective angular-momentum balance owned by issue #5877.
pub fn aggregate_payload_loads(
    items: &[PayloadItem],
    node: &NodeResult,
) -> Result<AggregateLoad, InputError> {
    if node
        .apparent_acceleration_enu_m_s2
        .iter()
        .any(|value| !finite(*value))
    {
        return Err(InputError::NonFinite);
    }

    let mut ordered: Vec<&PayloadItem> = items.iter().collect();
    ordered.sort_by_key(|item| item.payload_id.as_str());
    let mut previous_id: Option<&str> = None;
    let mut total_mass = 0.0;
    let mut force = [0.0; 3];
    let mut moment = [0.0; 3];

    for item in ordered {
        if item.payload_id.is_empty() || item.payload_id.trim() != item.payload_id.as_str() {
            return Err(InputError::EmptyPayloadId);
        }
        if previous_id == Some(item.payload_id.as_str()) {
            return Err(InputError::DuplicatePayloadId);
        }
        previous_id = Some(item.payload_id.as_str());
        if !finite(item.mass_kg)
            || item
                .offset_from_node_enu_m
                .iter()
                .any(|value| !finite(*value))
        {
            return Err(InputError::NonFinite);
        }
        if item.mass_kg < 0.0 {
            return Err(InputError::NegativeMass);
        }

        let reaction = [
            item.mass_kg * node.apparent_acceleration_enu_m_s2[0],
            item.mass_kg * node.apparent_acceleration_enu_m_s2[1],
            item.mass_kg * node.apparent_acceleration_enu_m_s2[2],
        ];
        let offset = item.offset_from_node_enu_m;
        let torque = [
            offset[1] * reaction[2] - offset[2] * reaction[1],
            offset[2] * reaction[0] - offset[0] * reaction[2],
            offset[0] * reaction[1] - offset[1] * reaction[0],
        ];
        total_mass += item.mass_kg;
        for (sum, value) in force.iter_mut().zip(reaction.iter()) {
            *sum += *value;
        }
        for (sum, value) in moment.iter_mut().zip(torque.iter()) {
            *sum += *value;
        }
    }

    let values = [
        total_mass,
        force[0],
        force[1],
        force[2],
        moment[0],
        moment[1],
        moment[2],
    ];
    if values.iter().any(|value| !finite(*value)) {
        return Err(InputError::NonFinite);
    }
    Ok(AggregateLoad {
        total_mass_kg: total_mass,
        payload_count: items.len(),
        reaction_force_on_node_enu_n: force,
        moment_about_node_origin_enu_nm: moment,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(latitude_deg: f64, mass_kg: f64) -> NodeInput {
        NodeInput {
            altitude_m: 400_000.0,
            geocentric_latitude_deg: latitude_deg,
            payload_mass_kg: mass_kg,
            minimum_elevation_deg: 10.0,
            epoch_tai_ns: 1_798_000_000_000_000_000,
            local_basis_id: "node-enu-test".into(),
        }
    }

    #[test]
    fn equatorial_400_km_known_answer() {
        let node = evaluate_node(input(0.0, 1.0)).unwrap();
        assert_eq!(node.model_id, MODEL_ID);
        assert!((node.apparent_gravity_g - 0.881_025_456_940_731_2).abs() < 1.0e-12);
        assert!((node.earth_fixed_velocity_enu_m_s[0] - 494.269_544_897_55).abs() < 1.0e-9);
        assert!(
            (node.ground_arc_distance_m / 1000.0 - 1344.211_194_687_220_8).abs() < 1.0e-8
        );
    }

    #[test]
    fn latitude_mirror_and_poles() {
        let north = evaluate_node(input(35.0, 1.0)).unwrap();
        let south = evaluate_node(input(-35.0, 1.0)).unwrap();
        assert!((north.apparent_gravity_m_s2 - south.apparent_gravity_m_s2).abs() < 1.0e-12);
        assert!(
            (north.apparent_acceleration_enu_m_s2[1]
                + south.apparent_acceleration_enu_m_s2[1])
                .abs()
                < 1.0e-12
        );
        let pole = evaluate_node(input(90.0, 1.0)).unwrap();
        assert!(norm3(pole.centrifugal_enu_m_s2) < 1.0e-12);
    }

    #[test]
    fn support_reaction_is_equal_and_opposite() {
        let node = evaluate_node(input(20.0, 2.0)).unwrap();
        for (support, reaction) in node
            .support_force_on_payload_enu_n
            .iter()
            .zip(node.payload_reaction_on_node_enu_n.iter())
        {
            assert!((*support + *reaction).abs() < 1.0e-12);
        }
    }

    #[test]
    fn aggregate_force_moment_and_order_invariance() {
        let node = evaluate_node(input(0.0, 0.0)).unwrap();
        let east = PayloadItem {
            payload_id: "a".into(),
            mass_kg: 2.0,
            offset_from_node_enu_m: [3.0, 0.0, 0.0],
        };
        let centre = PayloadItem {
            payload_id: "b".into(),
            mass_kg: 1.0,
            offset_from_node_enu_m: [0.0; 3],
        };
        let ab = aggregate_payload_loads(&[east.clone(), centre.clone()], &node).unwrap();
        let ba = aggregate_payload_loads(&[centre, east], &node).unwrap();
        assert_eq!(ab, ba);
        assert!((ab.total_mass_kg - 3.0).abs() < 1.0e-12);
        assert!(
            (ab.moment_about_node_origin_enu_nm[1]
                - 6.0 * node.apparent_gravity_m_s2)
                .abs()
                < 1.0e-10
        );
    }

    #[test]
    fn invalid_and_overflow_inputs_fail_closed() {
        assert_eq!(
            evaluate_node(NodeInput {
                altitude_m: -1.0,
                ..input(0.0, 0.0)
            }),
            Err(InputError::NegativeAltitude)
        );
        assert_eq!(
            evaluate_node(NodeInput {
                geocentric_latitude_deg: 91.0,
                ..input(0.0, 0.0)
            }),
            Err(InputError::LatitudeOutOfRange)
        );
        assert_eq!(
            evaluate_node(NodeInput {
                altitude_m: f64::NAN,
                ..input(0.0, 0.0)
            }),
            Err(InputError::NonFinite)
        );
        assert_eq!(
            evaluate_node(NodeInput {
                local_basis_id: " ".into(),
                ..input(0.0, 0.0)
            }),
            Err(InputError::EmptyBasisId)
        );

        let node = evaluate_node(input(0.0, 0.0)).unwrap();
        let duplicate = [
            PayloadItem {
                payload_id: "x".into(),
                mass_kg: 1.0,
                offset_from_node_enu_m: [0.0; 3],
            },
            PayloadItem {
                payload_id: "x".into(),
                mass_kg: 2.0,
                offset_from_node_enu_m: [0.0; 3],
            },
        ];
        assert_eq!(
            aggregate_payload_loads(&duplicate, &node),
            Err(InputError::DuplicatePayloadId)
        );
        let overflow = [PayloadItem {
            payload_id: "large".into(),
            mass_kg: f64::MAX,
            offset_from_node_enu_m: [0.0; 3],
        }];
        assert_eq!(
            aggregate_payload_loads(&overflow, &node),
            Err(InputError::NonFinite)
        );
    }

    #[test]
    fn relative_velocity_requires_matching_epoch_and_basis() {
        let node = evaluate_node(input(0.0, 0.0)).unwrap();
        let valid = VelocityInput {
            epoch_tai_ns: node.epoch_tai_ns,
            local_basis_id: node.local_basis_id.clone(),
            velocity_enu_m_s: [7_000.0, 100.0, 20.0],
        };
        let relative = relative_velocity_enu_m_s(&valid, &node).unwrap();
        assert!((relative[0] - (7_000.0 - node.earth_fixed_velocity_enu_m_s[0])).abs() < 1.0e-12);
        assert!((relative[1] - 100.0).abs() < 1.0e-12);
        assert!((relative[2] - 20.0).abs() < 1.0e-12);

        let wrong_epoch = VelocityInput { epoch_tai_ns: valid.epoch_tai_ns + 1, ..valid.clone() };
        assert_eq!(relative_velocity_enu_m_s(&wrong_epoch, &node), Err(InputError::EpochMismatch));
        let wrong_basis = VelocityInput { local_basis_id: "different-enu".into(), ..valid.clone() };
        assert_eq!(relative_velocity_enu_m_s(&wrong_basis, &node), Err(InputError::BasisMismatch));
        let non_finite = VelocityInput { velocity_enu_m_s: [f64::NAN, 0.0, 0.0], ..valid };
        assert_eq!(relative_velocity_enu_m_s(&non_finite, &node), Err(InputError::NonFinite));
    }
}
