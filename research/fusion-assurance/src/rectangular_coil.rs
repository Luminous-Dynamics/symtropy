//! Finite-area axisymmetric poloidal-field coil sources.
//!
//! A rectangular winding pack is integrated as a weighted collection of
//! circular-loop Green functions. EFIT AF skew is supported: left/right sides
//! remain vertical while top/bottom sides shear. The separate AF2 convention is
//! deliberately rejected until an independently verified coordinate mapping is
//! available.

use crate::circular_coil::{circular_loop_flux_wb, CircularLoop};
use crate::ModelError;
use std::collections::HashMap;

/// Axisymmetric rectangular winding pack, represented by total ampere-turns.
///
/// Width is the radial side span in metres. Height is the vertical side length
/// in metres. AF (angle1_deg) tilts the top and bottom sides while keeping the
/// left and right sides vertical. The implementation uses the affine map:
///
/// R = R_center + u
/// Z = Z_center + v + u * tan(AF)
///
/// where u and v lie in the centred radial and vertical intervals.
/// ampere_turns is total NI for this entire pack and is distributed uniformly
/// by quadrature. It is not the per-filament current.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RectangularCoil {
    pub center_r_m: f64,
    pub center_z_m: f64,
    pub width_m: f64,
    pub height_m: f64,
    pub ampere_turns: f64,
    pub angle1_deg: f64,
    pub angle2_deg: f64,
}

impl RectangularCoil {
    pub fn validate(&self) -> Result<(), ModelError> {
        for (name, value) in [
            ("coil center R", self.center_r_m),
            ("coil center Z", self.center_z_m),
            ("coil width", self.width_m),
            ("coil height", self.height_m),
            ("coil ampere-turns", self.ampere_turns),
            ("coil AF angle", self.angle1_deg),
            ("coil AF2 angle", self.angle2_deg),
        ] {
            if !value.is_finite() {
                return Err(ModelError::InvalidValue(name));
            }
        }
        if self.width_m <= 0.0 || self.height_m <= 0.0 {
            return Err(ModelError::InvalidValue("coil width and height must be > 0"));
        }
        if self.center_r_m - 0.5 * self.width_m <= 0.0 {
            return Err(ModelError::InvalidValue(
                "coil radial interval must remain strictly outside R=0",
            ));
        }
        if self.angle2_deg.abs() > 1.0e-12 {
            return Err(ModelError::InvalidValue(
                "AF2 skew is not implemented; refusing unverified geometry",
            ));
        }
        let shear = self.angle1_deg.to_radians().tan();
        if !shear.is_finite() {
            return Err(ModelError::InvalidValue("AF angle produces non-finite shear"));
        }
        Ok(())
    }
}

/// Geometry row from the public FEC coil dictionary.
///
/// Multiple conductor elements can share one input column. For MAST, rows
/// represent individual turns; for DIII-D, a row generally represents a whole
/// lumped winding pack. The adapter below divides the total ampere-turns equally
/// over rows with the same input_column.
#[derive(Debug, Clone, PartialEq)]
pub struct CoilGeometryElement {
    pub coil_name: String,
    pub input_column: String,
    pub center_r_m: f64,
    pub center_z_m: f64,
    pub width_m: f64,
    pub height_m: f64,
    pub angle1_deg: f64,
    pub angle2_deg: f64,
}

impl CoilGeometryElement {
    fn validate(&self) -> Result<(), ModelError> {
        if self.coil_name.trim().is_empty() || self.input_column.trim().is_empty() {
            return Err(ModelError::InvalidValue("coil name and input column must be non-empty"));
        }
        RectangularCoil {
            center_r_m: self.center_r_m,
            center_z_m: self.center_z_m,
            width_m: self.width_m,
            height_m: self.height_m,
            ampere_turns: 0.0,
            angle1_deg: self.angle1_deg,
            angle2_deg: self.angle2_deg,
        }
        .validate()
    }
}

/// Explicit normalization convention for current signals mapped to coil geometry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoilCurrentConvention {
    /// Signal is the total kA-turn value for all geometry rows sharing this column.
    /// The value is converted to A-turn and divided equally over those rows.
    TotalKiloampereTurns,
    /// Signal is kA of current per conductor turn. Each geometry row is one turn,
    /// so the same converted current is assigned to each row without division.
    KiloamperesPerTurn,
}

/// Convert FEC geometry rows and explicit current conventions to finite-area packs.
///
/// One snapshot value per input column is supplied after it has been aligned to
/// the desired EFIT timestamp. Current values are kA or kA-turn as declared by
/// convention_by_input. The result stores ampere-turns per geometry element.
///
/// For TotalKiloampereTurns, distribution_weight_by_coil_name is mandatory.
/// Fractions for all elements sharing an input column must sum to one. This
/// avoids assuming equal current splits between parallel-fed branches.
///
/// For KiloamperesPerTurn, each geometry row is one conductor turn and the same
/// per-turn current is applied to each row. This convention must be explicitly
/// supported by the source documentation; it is not inferred from row count.
///
/// Ambiguous kA channels (e.g. ECOILA, TF, EFPS and MAST solenoid in the current
/// FEC public dictionary) must be excluded unless an independent source establishes
/// the winding/current convention and current split.
pub fn distribute_coil_currents_by_convention(
    elements: &[CoilGeometryElement],
    current_kilo_by_input: &HashMap<String, f64>,
    convention_by_input: &HashMap<String, CoilCurrentConvention>,
    distribution_weight_by_coil_name: &HashMap<String, f64>,
) -> Result<Vec<RectangularCoil>, ModelError> {
    use std::collections::{HashMap, HashSet};

    let mut seen_names = HashSet::new();
    let mut weight_sums_by_input: HashMap<&str, f64> = HashMap::new();
    let mut conventions_by_input: HashMap<&str, CoilCurrentConvention> = HashMap::new();

    for element in elements {
        element.validate()?;
        if !seen_names.insert(element.coil_name.as_str()) {
            return Err(ModelError::InvalidValue("coil_name must be unique within geometry input"));
        }

        let convention = convention_by_input
            .get(&element.input_column)
            .copied()
            .ok_or(ModelError::InvalidValue(
                "missing explicit current convention for coil input column",
            ))?;
        if let Some(existing) = conventions_by_input.insert(element.input_column.as_str(), convention) {
            if existing != convention {
                return Err(ModelError::InvalidValue(
                    "one input column cannot have conflicting current conventions",
                ));
            }
        }

        if convention == CoilCurrentConvention::TotalKiloampereTurns {
            let weight = distribution_weight_by_coil_name
                .get(&element.coil_name)
                .copied()
                .ok_or(ModelError::InvalidValue(
                    "missing explicit ampere-turn distribution weight for geometry element",
                ))?;
            if !weight.is_finite() || weight < 0.0 {
                return Err(ModelError::InvalidValue(
                    "ampere-turn distribution weights must be finite and >= 0",
                ));
            }
            *weight_sums_by_input.entry(element.input_column.as_str()).or_insert(0.0) += weight;
        }
    }

    for (input_column, sum) in &weight_sums_by_input {
        if !sum.is_finite() || (*sum - 1.0).abs() > 1.0e-9 {
            return Err(ModelError::InvalidValue(
                "ampere-turn distribution weights for each input column must sum to one",
            ));
        }
        if !current_kilo_by_input.contains_key(*input_column) {
            return Err(ModelError::InvalidValue("missing current snapshot for coil input column"));
        }
    }

    let mut result = Vec::with_capacity(elements.len());
    for element in elements {
        let current_kilo = current_kilo_by_input
            .get(&element.input_column)
            .copied()
            .ok_or(ModelError::InvalidValue(
                "missing current snapshot for coil input column",
            ))?;
        if !current_kilo.is_finite() {
            return Err(ModelError::InvalidValue("coil current snapshot must be finite"));
        }
        let convention = convention_by_input[&element.input_column];
        let current_a = current_kilo * 1_000.0;
        let per_element_ampere_turns = match convention {
            CoilCurrentConvention::TotalKiloampereTurns => {
                current_a * distribution_weight_by_coil_name[&element.coil_name]
            }
            CoilCurrentConvention::KiloamperesPerTurn => current_a,
        };
        if !per_element_ampere_turns.is_finite() {
            return Err(ModelError::InvalidValue("converted coil ampere-turns overflowed"));
        }

        result.push(RectangularCoil {
            center_r_m: element.center_r_m,
            center_z_m: element.center_z_m,
            width_m: element.width_m,
            height_m: element.height_m,
            ampere_turns: per_element_ampere_turns,
            angle1_deg: element.angle1_deg,
            angle2_deg: element.angle2_deg,
        });
    }
    Ok(result)
}

/// Explicit equal-share convenience adapter for already-validated total A-turns.
///
/// This helper assumes identical ampere-turn share across all geometry rows
/// mapped to an input column. Do not use it for parallel-fed winding branches
/// unless equal share has been independently established.
pub fn distribute_ampere_turns_equally_by_input_column(
    elements: &[CoilGeometryElement],
    total_ampere_turns_by_input: &HashMap<String, f64>,
) -> Result<Vec<RectangularCoil>, ModelError> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for element in elements {
        element.validate()?;
        *counts.entry(element.input_column.as_str()).or_insert(0) += 1;
    }

    let mut result = Vec::with_capacity(elements.len());
    for element in elements {
        let total = total_ampere_turns_by_input
            .get(&element.input_column)
            .copied()
            .ok_or(ModelError::InvalidValue(
                "missing total ampere-turn value for coil input column",
            ))?;
        if !total.is_finite() {
            return Err(ModelError::InvalidValue("total coil ampere-turns must be finite"));
        }
        let count = *counts
            .get(element.input_column.as_str())
            .ok_or(ModelError::InvalidValue("coil input-column count is missing"))?;
        if count == 0 {
            return Err(ModelError::InvalidValue("coil input-column count must be > 0"));
        }
        result.push(RectangularCoil {
            center_r_m: element.center_r_m,
            center_z_m: element.center_z_m,
            width_m: element.width_m,
            height_m: element.height_m,
            ampere_turns: total / count as f64,
            angle1_deg: element.angle1_deg,
            angle2_deg: element.angle2_deg,
        });
    }
    Ok(result)
}

const GL2: [(f64, f64); 2] = [
    (-0.577_350_269_189_625_7, 1.0),
    (0.577_350_269_189_625_7, 1.0),
];

const GL4: [(f64, f64); 4] = [
    (-0.861_136_311_594_052_6, 0.347_854_845_137_453_85),
    (-0.339_981_043_584_856_3, 0.652_145_154_862_546_1),
    (0.339_981_043_584_856_3, 0.652_145_154_862_546_1),
    (0.861_136_311_594_052_6, 0.347_854_845_137_453_85),
];

const GL8: [(f64, f64); 8] = [
    (-0.960_289_856_497_536_3, 0.101_228_536_290_376_3),
    (-0.796_666_477_413_626_7, 0.222_381_034_453_374_5),
    (-0.525_532_409_916_329_0, 0.313_706_645_877_887_3),
    (-0.183_434_642_495_649_8, 0.362_683_783_378_362_0),
    (0.183_434_642_495_649_8, 0.362_683_783_378_362_0),
    (0.525_532_409_916_329_0, 0.313_706_645_877_887_3),
    (0.796_666_477_413_626_7, 0.222_381_034_453_374_5),
    (0.960_289_856_497_536_3, 0.101_228_536_290_376_3),
];

fn gauss_legendre_rule(order: usize) -> Result<&'static [(f64, f64)], ModelError> {
    match order {
        2 => Ok(&GL2),
        4 => Ok(&GL4),
        8 => Ok(&GL8),
        _ => Err(ModelError::InvalidValue(
            "quadrature order must be one of 2, 4, or 8",
        )),
    }
}

/// Flux from one finite-area winding pack at a cylindrical point.
///
/// Integrates the circular-loop kernel using tensor-product Gauss-Legendre
/// quadrature. Quadrature order is 2, 4 or 8 in each cross-section direction.
/// A point exactly on a quadrature filament is rejected rather than hidden.
pub fn rectangular_coil_flux_wb(
    evaluation_r_m: f64,
    evaluation_z_m: f64,
    coil: RectangularCoil,
    quadrature_order: usize,
) -> Result<f64, ModelError> {
    coil.validate()?;
    let rule = gauss_legendre_rule(quadrature_order)?;
    if !evaluation_r_m.is_finite() || evaluation_r_m < 0.0 || !evaluation_z_m.is_finite() {
        return Err(ModelError::InvalidValue("evaluation coordinates are invalid"));
    }
    if coil.ampere_turns == 0.0 || evaluation_r_m == 0.0 {
        return Ok(0.0);
    }

    let half_width = 0.5 * coil.width_m;
    let half_height = 0.5 * coil.height_m;
    let shear = coil.angle1_deg.to_radians().tan();

    // Transform the evaluation point into the pack's unsheared (u,v) coordinates.
    // If the point lies inside the finite winding cross-section, split the
    // integration rectangle at that point. Gauss nodes are interior to each
    // subrectangle, so no thin-filament sample is placed exactly on the
    // integrable logarithmic singularity.
    let eval_u = evaluation_r_m - coil.center_r_m;
    let eval_v = evaluation_z_m - coil.center_z_m - eval_u * shear;
    let mut u_segments = vec![(-half_width, half_width)];
    let mut v_segments = vec![(-half_height, half_height)];

    if eval_u > -half_width && eval_u < half_width {
        u_segments = vec![(-half_width, eval_u), (eval_u, half_width)];
    }
    if eval_v > -half_height && eval_v < half_height {
        v_segments = vec![(-half_height, eval_v), (eval_v, half_height)];
    }

    let mut total_flux = 0.0;
    for &(u_lo, u_hi) in &u_segments {
        let u_mid = 0.5 * (u_lo + u_hi);
        let u_half = 0.5 * (u_hi - u_lo);
        for &(v_lo, v_hi) in &v_segments {
            let v_mid = 0.5 * (v_lo + v_hi);
            let v_half = 0.5 * (v_hi - v_lo);
            for &(radial_node, radial_weight) in rule {
                let u = u_mid + u_half * radial_node;
                let source_r = coil.center_r_m + u;
                for &(vertical_node, vertical_weight) in rule {
                    let v = v_mid + v_half * vertical_node;
                    let source_z = coil.center_z_m + v + u * shear;
                    // Uniform total NI over the original area; the segment
                    // Jacobian accounts for any subdivision around the point.
                    let filament_ampere_turns = coil.ampere_turns
                        * (u_half * v_half / (coil.width_m * coil.height_m))
                        * radial_weight
                        * vertical_weight;
                    let contribution = circular_loop_flux_wb(
                        evaluation_r_m,
                        evaluation_z_m,
                        CircularLoop {
                            radius_m: source_r,
                            z_m: source_z,
                            current_a: filament_ampere_turns,
                            turns: 1,
                        },
                    )?;
                    total_flux += contribution;
                    if !total_flux.is_finite() {
                        return Err(ModelError::InvalidValue(
                            "rectangular-coil flux integration overflowed",
                        ));
                    }
                }
            }
        }
    }
    Ok(total_flux)
}

/// Superpose finite-area coil flux over a grid with layout [z_index][r_index].
pub fn rectangular_coil_vacuum_flux_grid_wb(
    coils: &[RectangularCoil],
    radii_m: &[f64],
    heights_m: &[f64],
    quadrature_order: usize,
) -> Result<Vec<Vec<f64>>, ModelError> {
    gauss_legendre_rule(quadrature_order)?;
    for coil in coils {
        coil.validate()?;
    }
    for radius in radii_m {
        if !radius.is_finite() || *radius < 0.0 {
            return Err(ModelError::InvalidValue("grid R values must be finite and >= 0"));
        }
    }
    for height in heights_m {
        if !height.is_finite() {
            return Err(ModelError::InvalidValue("grid Z values must be finite"));
        }
    }

    let mut grid = Vec::with_capacity(heights_m.len());
    for &z in heights_m {
        let mut row = Vec::with_capacity(radii_m.len());
        for &r in radii_m {
            let mut total = 0.0;
            for &coil in coils {
                total += rectangular_coil_flux_wb(r, z, *coil, quadrature_order)?;
            }
            if !total.is_finite() {
                return Err(ModelError::InvalidValue(
                    "rectangular-coil superposition overflowed",
                ));
            }
            row.push(total);
        }
        grid.push(row);
    }
    Ok(grid)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack() -> RectangularCoil {
        RectangularCoil {
            center_r_m: 1.5,
            center_z_m: 0.0,
            width_m: 0.4,
            height_m: 0.2,
            ampere_turns: 100_000.0,
            angle1_deg: 0.0,
            angle2_deg: 0.0,
        }
    }

    #[test]
    fn quadrature_converges_for_off_pack_evaluation() {
        let coil = RectangularCoil { angle1_deg: 30.0, ..pack() };
        let q2 = rectangular_coil_flux_wb(1.1, 0.2, coil, 2).unwrap();
        let q4 = rectangular_coil_flux_wb(1.1, 0.2, coil, 4).unwrap();
        let q8 = rectangular_coil_flux_wb(1.1, 0.2, coil, 8).unwrap();
        let err_2 = (q2 - q8).abs();
        let err_4 = (q4 - q8).abs();
        assert!(err_4 < 1.0e-5 * q8.abs());
        assert!(err_4 < err_2);
    }

    #[test]
    fn af_skew_reflects_across_vertical_midplane() {
        let positive = RectangularCoil { angle1_deg: 30.0, ..pack() };
        let negative = RectangularCoil { angle1_deg: -30.0, ..pack() };
        let upper = rectangular_coil_flux_wb(1.1, 0.25, positive, 8).unwrap();
        let reflected = rectangular_coil_flux_wb(1.1, -0.25, negative, 8).unwrap();
        assert!((upper - reflected).abs() < 1.0e-11 * upper.abs().max(1.0));
    }

    #[test]
    fn zero_skew_rectangle_matches_centred_filament_in_small_pack_limit() {
        let tiny = RectangularCoil {
            width_m: 1.0e-4,
            height_m: 1.0e-4,
            ..pack()
        };
        let rectangle_flux = rectangular_coil_flux_wb(1.1, 0.25, tiny, 4).unwrap();
        let filament_flux = circular_loop_flux_wb(
            1.1,
            0.25,
            CircularLoop {
                radius_m: tiny.center_r_m,
                z_m: tiny.center_z_m,
                current_a: tiny.ampere_turns,
                turns: 1,
            },
        )
        .unwrap();
        assert!((rectangle_flux - filament_flux).abs() / filament_flux.abs() < 1.0e-6);
    }

    #[test]
    fn explicit_total_kiloampere_turn_weights_preserve_input_total() {
        let element = |name: &str, column: &str, r: f64| CoilGeometryElement {
            coil_name: name.to_string(),
            input_column: column.to_string(),
            center_r_m: r,
            center_z_m: 0.0,
            width_m: 0.02,
            height_m: 0.02,
            angle1_deg: 0.0,
            angle2_deg: 0.0,
        };
        let geometry = vec![
            element("P2-inner", "magnetics_p2l_current", 1.0),
            element("P2-outer", "magnetics_p2l_current", 1.01),
            element("F1A", "magnetics_F1A", 1.8),
        ];
        let currents = HashMap::from([
            ("magnetics_p2l_current".to_string(), 90.0),
            ("magnetics_F1A".to_string(), -55.0),
        ]);
        let conventions = HashMap::from([
            ("magnetics_p2l_current".to_string(), CoilCurrentConvention::TotalKiloampereTurns),
            ("magnetics_F1A".to_string(), CoilCurrentConvention::TotalKiloampereTurns),
        ]);
        let weights = HashMap::from([
            ("P2-inner".to_string(), 0.7),
            ("P2-outer".to_string(), 0.3),
            ("F1A".to_string(), 1.0),
        ]);
        let sources = distribute_coil_currents_by_convention(
            &geometry, &currents, &conventions, &weights,
        ).unwrap();
        assert!((sources[0].ampere_turns - 63_000.0).abs() < 1.0e-9);
        assert!((sources[1].ampere_turns - 27_000.0).abs() < 1.0e-9);
        assert!((sources[2].ampere_turns + 55_000.0).abs() < 1.0e-9);
        assert!((sources[0].ampere_turns + sources[1].ampere_turns - 90_000.0).abs() < 1.0e-9);
    }

    #[test]
    fn per_turn_kiloamperes_are_repeated_without_turn_multiplier() {
        let elements = vec![
            CoilGeometryElement {
                coil_name: "turn-1".to_string(), input_column: "coil_current".to_string(),
                center_r_m: 1.0, center_z_m: 0.0, width_m: 0.02, height_m: 0.02,
                angle1_deg: 0.0, angle2_deg: 0.0,
            },
            CoilGeometryElement {
                coil_name: "turn-2".to_string(), input_column: "coil_current".to_string(),
                center_r_m: 1.01, center_z_m: 0.0, width_m: 0.02, height_m: 0.02,
                angle1_deg: 0.0, angle2_deg: 0.0,
            },
        ];
        let currents = HashMap::from([("coil_current".to_string(), 50.0)]);
        let conventions = HashMap::from([(
            "coil_current".to_string(), CoilCurrentConvention::KiloamperesPerTurn,
        )]);
        let coils = distribute_coil_currents_by_convention(
            &elements, &currents, &conventions, &HashMap::new(),
        ).unwrap();
        assert!((coils[0].ampere_turns - 50_000.0).abs() < 1.0e-9);
        assert!((coils[1].ampere_turns - 50_000.0).abs() < 1.0e-9);
    }

    #[test]
    fn ambiguous_or_incomplete_current_allocation_fails_closed() {
        let elements = vec![
            CoilGeometryElement {
                coil_name: "parallel-a".to_string(), input_column: "shared".to_string(),
                center_r_m: 1.0, center_z_m: 0.0, width_m: 0.02, height_m: 0.02,
                angle1_deg: 0.0, angle2_deg: 0.0,
            },
            CoilGeometryElement {
                coil_name: "parallel-b".to_string(), input_column: "shared".to_string(),
                center_r_m: 1.1, center_z_m: 0.0, width_m: 0.02, height_m: 0.02,
                angle1_deg: 0.0, angle2_deg: 0.0,
            },
        ];
        let currents = HashMap::from([("shared".to_string(), 100.0)]);
        let conventions = HashMap::from([("shared".to_string(), CoilCurrentConvention::TotalKiloampereTurns)]);
        assert!(distribute_coil_currents_by_convention(
            &elements, &currents, &conventions, &HashMap::new(),
        ).is_err());
        let incomplete = HashMap::from([("parallel-a".to_string(), 1.0)]);
        assert!(distribute_coil_currents_by_convention(
            &elements, &currents, &conventions, &incomplete,
        ).is_err());
        let wrong_sum = HashMap::from([
            ("parallel-a".to_string(), 0.5),
            ("parallel-b".to_string(), 0.6),
        ]);
        assert!(distribute_coil_currents_by_convention(
            &elements, &currents, &conventions, &wrong_sum,
        ).is_err());
    }

    #[test]
    fn missing_input_current_and_af2_fail_closed() {
        let element = CoilGeometryElement {
            coil_name: "F1A".to_string(),
            input_column: "magnetics_F1A".to_string(),
            center_r_m: 1.8,
            center_z_m: 0.2,
            width_m: 0.2,
            height_m: 0.2,
            angle1_deg: 0.0,
            angle2_deg: 5.0,
        };
        let conventions = HashMap::from([(
            "magnetics_F1A".to_string(), CoilCurrentConvention::TotalKiloampereTurns,
        )]);
        let weights = HashMap::from([("F1A".to_string(), 1.0)]);
        assert!(distribute_coil_currents_by_convention(
            &[element.clone()], &HashMap::new(), &conventions, &weights,
        ).is_err());
        assert!(element.validate().is_err());
    }

    #[test]
    fn unsupported_quadrature_order_is_rejected() {
        assert!(rectangular_coil_flux_wb(1.0, 0.0, pack(), 3).is_err());
    }

    #[test]
    fn rectangular_grid_has_expected_shape() {
        let grid = rectangular_coil_vacuum_flux_grid_wb(
            &[pack()],
            &[0.8, 1.0, 1.2],
            &[-0.5, 0.0],
            4,
        )
        .unwrap();
        assert_eq!(grid.len(), 2);
        assert_eq!(grid[0].len(), 3);
    }

    #[test]
    fn evaluation_inside_pack_is_finite_after_domain_split() {
        let coil = pack();
        let flux = rectangular_coil_flux_wb(coil.center_r_m, coil.center_z_m, coil, 8).unwrap();
        assert!(flux.is_finite());
    }

    #[test]
    fn evaluation_at_original_quadrature_node_is_finite_after_domain_split() {
        let coil = RectangularCoil { angle1_deg: 30.0, ..pack() };
        let radial_node = 0.339_981_043_584_856_3;
        let vertical_node = 0.183_434_642_495_649_8;
        let r = coil.center_r_m + 0.5 * coil.width_m * radial_node;
        let z = coil.center_z_m
            + 0.5 * coil.height_m * vertical_node
            + (r - coil.center_r_m) * coil.angle1_deg.to_radians().tan();
        let flux = rectangular_coil_flux_wb(r, z, coil, 4).unwrap();
        assert!(flux.is_finite());
    }


    fn element(name: &str, column: &str, r: f64) -> CoilGeometryElement {
        CoilGeometryElement {
            coil_name: name.to_string(),
            input_column: column.to_string(),
            center_r_m: r,
            center_z_m: 0.0,
            width_m: 0.02,
            height_m: 0.02,
            angle1_deg: 0.0,
            angle2_deg: 0.0,
        }
    }

    #[test]
    fn total_kiloampere_turns_are_divided_over_geometry_rows() {
        let elements = vec![
            element("P2-turn-1", "magnetics_p2l_current", 1.0),
            element("P2-turn-2", "magnetics_p2l_current", 1.01),
            element("P2-turn-3", "magnetics_p2l_current", 1.02),
        ];
        let currents = HashMap::from([("magnetics_p2l_current".to_string(), 90.0)]);
        let conventions = HashMap::from([(
            "magnetics_p2l_current".to_string(),
            CoilCurrentConvention::TotalKiloampereTurns,
        )]);
        let coils = distribute_coil_currents_by_convention(&elements, &currents, &conventions).unwrap();
        assert_eq!(coils.len(), 3);
        assert!(coils.iter().all(|coil| (coil.ampere_turns - 30_000.0).abs() < 1.0e-9));
        let total = coils.iter().map(|coil| coil.ampere_turns).sum::<f64>();
        assert!((total - 90_000.0).abs() < 1.0e-9);
    }

    #[test]
    fn kiloamperes_per_turn_are_repeated_for_every_turn_element() {
        let elements = vec![
            element("Sol-turn-1", "magnetics_sol_current", 1.0),
            element("Sol-turn-2", "magnetics_sol_current", 1.01),
            element("Sol-turn-3", "magnetics_sol_current", 1.02),
        ];
        let currents = HashMap::from([("magnetics_sol_current".to_string(), 50.0)]);
        let conventions = HashMap::from([(
            "magnetics_sol_current".to_string(),
            CoilCurrentConvention::KiloamperesPerTurn,
        )]);
        let coils = distribute_coil_currents_by_convention(&elements, &currents, &conventions).unwrap();
        assert_eq!(coils.len(), 3);
        assert!(coils.iter().all(|coil| (coil.ampere_turns - 50_000.0).abs() < 1.0e-9));
        let total = coils.iter().map(|coil| coil.ampere_turns).sum::<f64>();
        assert!((total - 150_000.0).abs() < 1.0e-9);
    }

    #[test]
    fn current_normalization_is_never_inferred() {
        let elements = vec![element("F1A", "magnetics_F1A", 1.8)];
        let currents = HashMap::from([("magnetics_F1A".to_string(), 55.0)]);
        assert!(distribute_coil_currents_by_convention(
            &elements,
            &currents,
            &HashMap::new()
        )
        .is_err());
        let conventions = HashMap::from([(
            "magnetics_F1A".to_string(),
            CoilCurrentConvention::TotalKiloampereTurns,
        )]);
        assert!(distribute_coil_currents_by_convention(
            &elements,
            &HashMap::new(),
            &conventions
        )
        .is_err());
    }

}
