//! Precomputed geometry-only vacuum response bases.
//!
//! Coil geometry is fixed across EFIT frames. Computing every Green function
//! for every time slice repeats the same expensive elliptic-integral work.
//! This module separates the static response of each coil (Wb/rad per A-turn at
//! each grid point) from the dynamic current history, so one geometry build
//! can be reused across all frames of a shot.

use crate::circular_coil::{circular_loop_psi_wb_per_rad, CircularLoop};
use crate::rectangular_coil::{
    distribute_coil_currents_by_convention, rectangular_coil_psi_wb_per_rad,
    CoilCurrentConvention, CoilGeometryElement, RectangularCoil,
};
use crate::ModelError;
use std::collections::HashMap;

/// Exact in-memory identity for a reusable vacuum psi response basis.
///
/// This is not a cryptographic digest. It preserves the IEEE-754 bit patterns
/// of geometry and grid coordinates so cache reuse is allowed only for the
/// exact same declared inputs and kernel version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VacuumBasisKey {
    kernel_id: &'static str,
    quadrature_order: Option<u8>,
    geometry_bits: Vec<u64>,
    radii_bits: Vec<u64>,
    heights_bits: Vec<u64>,
}

impl VacuumBasisKey {
    pub fn kernel_id(&self) -> &'static str {
        self.kernel_id
    }

    pub fn quadrature_order(&self) -> Option<u8> {
        self.quadrature_order
    }

    pub fn geometry_word_count(&self) -> usize {
        self.geometry_bits.len()
    }

    pub fn grid_shape(&self) -> (usize, usize) {
        (self.heights_bits.len(), self.radii_bits.len())
    }
}

/// Static Green-function response basis.
///
/// Each source response is flattened in row-major [z_index][r_index] order
/// and measured in Wb/rad per ampere-turn. The input current arrays supplied
/// to apply_one / apply_history must therefore be SI ampere-turn values.
#[derive(Debug, Clone, PartialEq)]
pub struct VacuumPsiBasis {
    coil_count: usize,
    r_count: usize,
    z_count: usize,
    key: VacuumBasisKey,
    unit_response_wb_per_rad_per_ampere_turn: Vec<Vec<f64>>,
}

impl VacuumPsiBasis {
    /// Build a basis from ideal circular-loop geometry.
    ///
    /// The current and turns in the supplied CircularLoop values are ignored:
    /// these objects provide geometry only. Each unit response uses 1 A-turn.
    pub fn from_circular_geometry(
        coils: &[CircularLoop],
        radii_m: &[f64],
        heights_m: &[f64],
    ) -> Result<Self, ModelError> {
        if coils.is_empty() || radii_m.is_empty() || heights_m.is_empty() {
            return Err(ModelError::InvalidValue(
                "vacuum basis requires coils and a non-empty grid",
            ));
        }
        validate_grid(radii_m, heights_m)?;

        let mut responses = Vec::with_capacity(coils.len());
        for coil in coils {
            let unit = CircularLoop {
                radius_m: coil.radius_m,
                z_m: coil.z_m,
                current_a: 1.0,
                turns: 1,
            };
            unit.validate()?;
            let mut response = Vec::with_capacity(radii_m.len() * heights_m.len());
            for &z in heights_m {
                for &r in radii_m {
                    response.push(circular_loop_psi_wb_per_rad(r, z, unit)?);
                }
            }
            responses.push(response);
        }

        let key = VacuumBasisKey {
            kernel_id: "circular-loop-psi-wb-per-rad-v1",
            quadrature_order: None,
            geometry_bits: coils
                .iter()
                .flat_map(|coil| [coil.radius_m.to_bits(), coil.z_m.to_bits()])
                .collect(),
            radii_bits: radii_m.iter().map(|value| value.to_bits()).collect(),
            heights_bits: heights_m.iter().map(|value| value.to_bits()).collect(),
        };
        Ok(Self {
            coil_count: coils.len(),
            r_count: radii_m.len(),
            z_count: heights_m.len(),
            key,
            unit_response_wb_per_rad_per_ampere_turn: responses,
        })
    }

    /// Build a basis from finite-area rectangular winding-pack geometry.
    ///
    /// The ampere-turn values in the supplied packs are ignored: each response
    /// is calculated for exactly 1 A-turn. The caller supplies time-varying
    /// SI ampere-turn currents separately to apply_history.
    pub fn from_rectangular_geometry(
        coils: &[RectangularCoil],
        radii_m: &[f64],
        heights_m: &[f64],
        quadrature_order: usize,
    ) -> Result<Self, ModelError> {
        if coils.is_empty() || radii_m.is_empty() || heights_m.is_empty() {
            return Err(ModelError::InvalidValue(
                "vacuum basis requires coils and a non-empty grid",
            ));
        }
        validate_grid(radii_m, heights_m)?;

        let mut responses = Vec::with_capacity(coils.len());
        for coil in coils {
            let unit = RectangularCoil {
                ampere_turns: 1.0,
                ..*coil
            };
            unit.validate()?;
            let mut response = Vec::with_capacity(radii_m.len() * heights_m.len());
            for &z in heights_m {
                for &r in radii_m {
                    response.push(rectangular_coil_psi_wb_per_rad(
                        r,
                        z,
                        unit,
                        quadrature_order,
                    )?);
                }
            }
            responses.push(response);
        }

        let key = VacuumBasisKey {
            kernel_id: "rectangular-pack-psi-wb-per-rad-v1",
            quadrature_order: Some(quadrature_order as u8),
            geometry_bits: coils
                .iter()
                .flat_map(|coil| [
                    coil.center_r_m.to_bits(),
                    coil.center_z_m.to_bits(),
                    coil.width_m.to_bits(),
                    coil.height_m.to_bits(),
                    coil.angle1_deg.to_bits(),
                    coil.angle2_deg.to_bits(),
                ])
                .collect(),
            radii_bits: radii_m.iter().map(|value| value.to_bits()).collect(),
            heights_bits: heights_m.iter().map(|value| value.to_bits()).collect(),
        };
        Ok(Self {
            coil_count: coils.len(),
            r_count: radii_m.len(),
            z_count: heights_m.len(),
            key,
            unit_response_wb_per_rad_per_ampere_turn: responses,
        })
    }

    /// Exact geometry/kernel identity; current snapshots are deliberately excluded.
    pub fn cache_key(&self) -> &VacuumBasisKey {
        &self.key
    }

    /// Number of independent coil/conductor response maps in this basis.
    pub fn coil_count(&self) -> usize {
        self.coil_count
    }

    /// Grid dimensions (n_z, n_r).
    pub fn grid_shape(&self) -> (usize, usize) {
        (self.z_count, self.r_count)
    }

    /// Approximate heap payload of the response values, excluding Vec headers.
    pub fn response_payload_bytes(&self) -> usize {
        self.coil_count
            .saturating_mul(self.r_count)
            .saturating_mul(self.z_count)
            .saturating_mul(std::mem::size_of::<f64>())
    }

    /// Apply one frame of SI ampere-turn currents and return [z][r] psi in Wb/rad.
    pub fn apply_one(&self, ampere_turns: &[f64]) -> Result<Vec<Vec<f64>>, ModelError> {
        if ampere_turns.len() != self.coil_count {
            return Err(ModelError::DimensionMismatch("vacuum basis current count"));
        }
        if ampere_turns.iter().any(|value| !value.is_finite()) {
            return Err(ModelError::InvalidValue("vacuum basis currents must be finite"));
        }

        let point_count = self.r_count * self.z_count;
        let mut flat = vec![0.0; point_count];
        for (current, response) in ampere_turns
            .iter()
            .zip(self.unit_response_wb_per_rad_per_ampere_turn.iter())
        {
            if *current == 0.0 {
                continue;
            }
            for (total, unit_psi) in flat.iter_mut().zip(response.iter()) {
                *total += current * unit_psi;
                if !total.is_finite() {
                    return Err(ModelError::InvalidValue(
                        "vacuum psi basis superposition overflowed",
                    ));
                }
            }
        }

        Ok(flat
            .chunks_exact(self.r_count)
            .map(|row| row.to_vec())
            .collect())
    }

    /// Apply a time history: input is [frame][coil], output is [frame][z][r].
    ///
    /// The basis is immutable and reusable. This operation performs only
    /// multiply-add superposition; it does not evaluate elliptic integrals.
    pub fn apply_history(
        &self,
        ampere_turns_by_frame: &[Vec<f64>],
    ) -> Result<Vec<Vec<Vec<f64>>>, ModelError> {
        ampere_turns_by_frame
            .iter()
            .map(|currents| self.apply_one(currents))
            .collect()
    }
}

/// Cache identity for a pre-aggregated input-channel response operator.
///
/// Unlike VacuumBasisKey, this key includes the row-to-channel allocation
/// weights and current-unit conventions. It is an exact in-memory identity,
/// not a cryptographic digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputChannelBasisKey {
    kernel_id: &'static str,
    quadrature_order: u8,
    input_columns: Vec<String>,
    convention_codes: Vec<u8>,
    element_channel_indices: Vec<usize>,
    geometry_bits: Vec<u64>,
    allocation_bits: Vec<u64>,
    radii_bits: Vec<u64>,
    heights_bits: Vec<u64>,
}

impl InputChannelBasisKey {
    pub fn kernel_id(&self) -> &'static str {
        self.kernel_id
    }

    pub fn input_columns(&self) -> &[String] {
        &self.input_columns
    }

    pub fn quadrature_order(&self) -> usize {
        usize::from(self.quadrature_order)
    }

    pub fn geometry_word_count(&self) -> usize {
        self.geometry_bits.len()
    }

    pub fn allocation_word_count(&self) -> usize {
        self.allocation_bits.len()
    }

    pub fn grid_shape(&self) -> (usize, usize) {
        (self.heights_bits.len(), self.radii_bits.len())
    }
}

/// Compact Green operator aggregated by time-varying current input channel.
///
/// Many machine geometry rows draw from the same current signal. Building one
/// response map per conductor is useful for auditability but wasteful at run
/// time. This type sums the fixed geometry-row responses into one map per
/// input column.
///
/// The dynamic current input is one scalar per input_columns entry, in kA
/// or kA-turn according to the declared convention. Each response map is
/// therefore Wb/rad per kA-channel-unit. At run time, one frame costs only
/// O(number_of_channels * grid_points) multiply-adds, with no elliptic-integral
/// evaluations.
#[derive(Debug, Clone, PartialEq)]
pub struct InputChannelPsiBasis {
    element_count: usize,
    r_count: usize,
    z_count: usize,
    key: InputChannelBasisKey,
    input_columns: Vec<String>,
    response_wb_per_rad_per_kilo_unit: Vec<Vec<f64>>,
}

impl InputChannelPsiBasis {
    /// Build an input-channel response operator from ordered FEC geometry rows.
    ///
    /// distribution_weight_by_element must have one entry per geometry row
    /// in exactly the same source order as elements. See
    /// distribute_coil_currents_by_convention for the explicit Some/None
    /// contract. Current values are not supplied here and are not part of the
    /// cache key; this operator is reusable across all frames and shots with
    /// identical geometry and current conventions.
    pub fn from_rectangular_input_channels(
        elements: &[CoilGeometryElement],
        convention_by_input: &HashMap<String, CoilCurrentConvention>,
        distribution_weight_by_element: &[Option<f64>],
        radii_m: &[f64],
        heights_m: &[f64],
        quadrature_order: usize,
    ) -> Result<Self, ModelError> {
        if elements.is_empty() || radii_m.is_empty() || heights_m.is_empty() {
            return Err(ModelError::InvalidValue(
                "input-channel psi basis requires geometry rows and a non-empty grid",
            ));
        }
        validate_grid(radii_m, heights_m)?;

        // Preserve first-occurrence source ordering. A sorted map is not used:
        // the order is a declared part of the current-vector contract.
        let mut input_columns = Vec::new();
        let mut channel_index = HashMap::<String, usize>::new();
        for element in elements {
            if !channel_index.contains_key(&element.input_column) {
                let next = input_columns.len();
                channel_index.insert(element.input_column.clone(), next);
                input_columns.push(element.input_column.clone());
            }
        }

        let unit_current_by_input: HashMap<String, f64> = input_columns
            .iter()
            .map(|column| (column.clone(), 1.0))
            .collect();

        let element_channel_indices: Vec<usize> = elements
            .iter()
            .map(|element| channel_index[&element.input_column])
            .collect();
        let unit_element_coils = distribute_coil_currents_by_convention(
            elements,
            &unit_current_by_input,
            convention_by_input,
            distribution_weight_by_element,
        )?;

        let point_count = radii_m
            .len()
            .checked_mul(heights_m.len())
            .ok_or(ModelError::InvalidValue("input-channel psi grid size overflowed"))?;
        let mut responses = vec![vec![0.0; point_count]; input_columns.len()];

        for (element, coil) in elements.iter().zip(unit_element_coils.iter()) {
            let channel = channel_index[&element.input_column];
            let mut point_index = 0usize;
            for &z in heights_m {
                for &r in radii_m {
                    let value = rectangular_coil_psi_wb_per_rad(
                        r,
                        z,
                        *coil,
                        quadrature_order,
                    )?;
                    responses[channel][point_index] += value;
                    if !responses[channel][point_index].is_finite() {
                        return Err(ModelError::InvalidValue(
                            "input-channel psi response accumulation overflowed",
                        ));
                    }
                    point_index += 1;
                }
            }
            debug_assert_eq!(point_index, point_count);
        }

        let convention_codes: Vec<u8> = input_columns
            .iter()
            .map(|column| match convention_by_input[column] {
                CoilCurrentConvention::TotalKiloampereTurns => 1,
                CoilCurrentConvention::KiloamperesPerTurn => 2,
            })
            .collect();
        let geometry_bits = elements
            .iter()
            .flat_map(|element| [
                element.center_r_m.to_bits(),
                element.center_z_m.to_bits(),
                element.width_m.to_bits(),
                element.height_m.to_bits(),
                element.angle1_deg.to_bits(),
                element.angle2_deg.to_bits(),
            ])
            .collect();
        let allocation_bits = distribution_weight_by_element
            .iter()
            .map(|weight| match weight {
                Some(value) => value.to_bits(),
                None => u64::MAX,
            })
            .collect();
        let key = InputChannelBasisKey {
            kernel_id: "rectangular-input-channel-psi-wb-per-rad-per-kilo-v1",
            quadrature_order: u8::try_from(quadrature_order)
                .map_err(|_| ModelError::InvalidValue("quadrature order key overflowed"))?,
            input_columns: input_columns.clone(),
            convention_codes,
            element_channel_indices,
            geometry_bits,
            allocation_bits,
            radii_bits: radii_m.iter().map(|value| value.to_bits()).collect(),
            heights_bits: heights_m.iter().map(|value| value.to_bits()).collect(),
        };

        Ok(Self {
            element_count: elements.len(),
            r_count: radii_m.len(),
            z_count: heights_m.len(),
            key,
            input_columns,
            response_wb_per_rad_per_kilo_unit: responses,
        })
    }

    pub fn cache_key(&self) -> &InputChannelBasisKey {
        &self.key
    }

    /// Input current columns in the exact required vector order.
    pub fn input_columns(&self) -> &[String] {
        &self.input_columns
    }

    pub fn channel_count(&self) -> usize {
        self.input_columns.len()
    }

    pub fn element_count(&self) -> usize {
        self.element_count
    }

    pub fn grid_shape(&self) -> (usize, usize) {
        (self.z_count, self.r_count)
    }

    /// Response payload bytes after conductor rows have been aggregated.
    pub fn response_payload_bytes(&self) -> usize {
        self.channel_count()
            .saturating_mul(self.r_count)
            .saturating_mul(self.z_count)
            .saturating_mul(std::mem::size_of::<f64>())
    }

    /// Apply one current snapshot, in kA/kA-turn channel order, to produce psi.
    pub fn apply_one(&self, current_by_channel_kilo: &[f64]) -> Result<Vec<Vec<f64>>, ModelError> {
        if current_by_channel_kilo.len() != self.channel_count() {
            return Err(ModelError::DimensionMismatch(
                "input-channel current vector length",
            ));
        }
        if current_by_channel_kilo.iter().any(|value| !value.is_finite()) {
            return Err(ModelError::InvalidValue(
                "input-channel currents must be finite",
            ));
        }

        let point_count = self.r_count * self.z_count;
        let mut flat = vec![0.0; point_count];
        for (current, response) in current_by_channel_kilo
            .iter()
            .zip(self.response_wb_per_rad_per_kilo_unit.iter())
        {
            if *current == 0.0 {
                continue;
            }
            for (total, unit_response) in flat.iter_mut().zip(response.iter()) {
                *total += current * unit_response;
                if !total.is_finite() {
                    return Err(ModelError::InvalidValue(
                        "input-channel psi synthesis overflowed",
                    ));
                }
            }
        }

        Ok(flat
            .chunks_exact(self.r_count)
            .map(|row| row.to_vec())
            .collect())
    }

    /// Apply a shot history: input [frame][channel], output [frame][z][r].
    pub fn apply_history(
        &self,
        current_by_frame_kilo: &[Vec<f64>],
    ) -> Result<Vec<Vec<Vec<f64>>>, ModelError> {
        current_by_frame_kilo
            .iter()
            .map(|currents| self.apply_one(currents))
            .collect()
    }
}

fn validate_grid(radii_m: &[f64], heights_m: &[f64]) -> Result<(), ModelError> {
    for radius in radii_m {
        if !radius.is_finite() || *radius < 0.0 {
            return Err(ModelError::InvalidValue("vacuum basis R grid must be finite and >= 0"));
        }
    }
    for height in heights_m {
        if !height.is_finite() {
            return Err(ModelError::InvalidValue("vacuum basis Z grid must be finite"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circular_basis_matches_direct_single_frame_superposition() {
        let coils = [
            CircularLoop { radius_m: 1.0, z_m: 0.0, current_a: 99.0, turns: 7 },
            CircularLoop { radius_m: 0.7, z_m: 0.3, current_a: -4.0, turns: 2 },
        ];
        let radii = [0.2, 0.5, 0.8];
        let heights = [-0.2, 0.0, 0.2];
        let basis = VacuumPsiBasis::from_circular_geometry(&coils, &radii, &heights).unwrap();
        let currents = [120_000.0, -35_000.0];
        let grid = basis.apply_one(&currents).unwrap();

        for (zi, z) in heights.iter().enumerate() {
            for (ri, r) in radii.iter().enumerate() {
                let direct = circular_loop_psi_wb_per_rad(
                    *r,
                    *z,
                    CircularLoop { current_a: currents[0], turns: 1, ..coils[0] },
                )
                .unwrap()
                    + circular_loop_psi_wb_per_rad(
                        *r,
                        *z,
                        CircularLoop { current_a: currents[1], turns: 1, ..coils[1] },
                    )
                    .unwrap();
                assert!((grid[zi][ri] - direct).abs() < 1.0e-12 * direct.abs().max(1.0));
            }
        }
    }

    #[test]
    fn rectangular_basis_matches_direct_finite_area_source() {
        let coil = RectangularCoil {
            center_r_m: 1.5,
            center_z_m: 0.0,
            width_m: 0.3,
            height_m: 0.2,
            ampere_turns: 123.0,
            angle1_deg: 30.0,
            angle2_deg: 0.0,
        };
        let radii = [0.8, 1.1];
        let heights = [-0.2, 0.2];
        let basis = VacuumPsiBasis::from_rectangular_geometry(
            &[coil],
            &radii,
            &heights,
            4,
        )
        .unwrap();
        let grid = basis.apply_one(&[75_000.0]).unwrap();

        for (zi, z) in heights.iter().enumerate() {
            for (ri, r) in radii.iter().enumerate() {
                let direct = rectangular_coil_psi_wb_per_rad(
                    *r,
                    *z,
                    RectangularCoil { ampere_turns: 75_000.0, ..coil },
                    4,
                )
                .unwrap();
                assert!((grid[zi][ri] - direct).abs() < 1.0e-12 * direct.abs().max(1.0));
            }
        }
    }

    #[test]
    fn history_reuses_basis_and_preserves_frame_order() {
        let coil = CircularLoop { radius_m: 1.0, z_m: 0.0, current_a: 0.0, turns: 1 };
        let basis = VacuumPsiBasis::from_circular_geometry(&[coil], &[0.5], &[0.0, 0.2]).unwrap();
        let history = basis.apply_history(&[vec![10_000.0], vec![-10_000.0], vec![0.0]]).unwrap();
        assert_eq!(history.len(), 3);
        assert_eq!(history[0].len(), 2);
        assert_eq!(history[0][0].len(), 1);
        assert!((history[0][0][0] + history[1][0][0]).abs() < 1.0e-14);
        assert_eq!(history[2][0][0], 0.0);
    }

    #[test]
    fn basis_reports_memory_and_dimensions() {
        let coil = CircularLoop { radius_m: 1.0, z_m: 0.0, current_a: 0.0, turns: 1 };
        let basis =
            VacuumPsiBasis::from_circular_geometry(&[coil, coil], &[0.2, 0.4], &[-0.1, 0.1])
                .unwrap();
        assert_eq!(basis.coil_count(), 2);
        assert_eq!(basis.grid_shape(), (2, 2));
        assert_eq!(basis.response_payload_bytes(), 2 * 2 * 2 * 8);
    }

    #[test]
    fn dimension_and_non_finite_current_errors_are_explicit() {
        let coil = CircularLoop { radius_m: 1.0, z_m: 0.0, current_a: 0.0, turns: 1 };
        let basis = VacuumPsiBasis::from_circular_geometry(&[coil], &[0.5], &[0.0]).unwrap();
        assert!(basis.apply_one(&[]).is_err());
        assert!(basis.apply_one(&[f64::NAN]).is_err());
        assert!(basis.apply_history(&[vec![f64::INFINITY]]).is_err());
    }

    #[test]
    fn empty_geometry_or_grid_fails_closed() {
        let coil = CircularLoop { radius_m: 1.0, z_m: 0.0, current_a: 0.0, turns: 1 };
        assert!(VacuumPsiBasis::from_circular_geometry(&[], &[0.5], &[0.0]).is_err());
        assert!(VacuumPsiBasis::from_circular_geometry(&[coil], &[], &[0.0]).is_err());
        assert!(VacuumPsiBasis::from_circular_geometry(&[coil], &[0.5], &[]).is_err());
    }

    #[test]
    fn circular_cache_key_ignores_dynamic_current_but_tracks_geometry_and_grid() {
        let first = CircularLoop { radius_m: 1.0, z_m: 0.2, current_a: 10.0, turns: 3 };
        let same_geometry = CircularLoop { current_a: -900.0, turns: 77, ..first };
        let moved = CircularLoop { radius_m: 1.0001, ..first };
        let key_a = VacuumPsiBasis::from_circular_geometry(
            &[first],
            &[0.2, 0.4],
            &[-0.1, 0.1],
        )
            .unwrap().cache_key().clone();
        let key_same = VacuumPsiBasis::from_circular_geometry(
            &[same_geometry],
            &[0.2, 0.4],
            &[-0.1, 0.1],
        )
            .unwrap().cache_key().clone();
        let key_moved = VacuumPsiBasis::from_circular_geometry(&[moved], &[0.2, 0.4], &[-0.1, 0.1])
            .unwrap().cache_key().clone();
        let key_new_grid = VacuumPsiBasis::from_circular_geometry(
            &[first],
            &[0.2, 0.4001],
            &[-0.1, 0.1],
        )
            .unwrap().cache_key().clone();

        assert_eq!(key_a, key_same);
        assert_ne!(key_a, key_moved);
        assert_ne!(key_a, key_new_grid);
        assert_eq!(key_a.kernel_id(), "circular-loop-psi-wb-per-rad-v1");
        assert_eq!(key_a.quadrature_order(), None);
        assert_eq!(key_a.geometry_word_count(), 2);
        assert_eq!(key_a.grid_shape(), (2, 2));
    }

    #[test]
    fn rectangular_cache_key_tracks_geometry_af_and_quadrature() {
        let base = RectangularCoil {
            center_r_m: 1.5,
            center_z_m: 0.0,
            width_m: 0.3,
            height_m: 0.2,
            ampere_turns: 12.0,
            angle1_deg: 30.0,
            angle2_deg: 0.0,
        };
        let dynamic_current_changed = RectangularCoil { ampere_turns: -1.0e9, ..base };
        let af_changed = RectangularCoil { angle1_deg: 31.0, ..base };
        let key_a = VacuumPsiBasis::from_rectangular_geometry(&[base], &[0.8], &[0.1], 4)
            .unwrap().cache_key().clone();
        let key_same = VacuumPsiBasis::from_rectangular_geometry(
            &[dynamic_current_changed], &[0.8], &[0.1], 4,
        ).unwrap().cache_key().clone();
        let key_af = VacuumPsiBasis::from_rectangular_geometry(&[af_changed], &[0.8], &[0.1], 4)
            .unwrap().cache_key().clone();
        let key_order = VacuumPsiBasis::from_rectangular_geometry(&[base], &[0.8], &[0.1], 8)
            .unwrap().cache_key().clone();

        assert_eq!(key_a, key_same);
        assert_ne!(key_a, key_af);
        assert_ne!(key_a, key_order);
        assert_eq!(key_a.kernel_id(), "rectangular-pack-psi-wb-per-rad-v1");
        assert_eq!(key_a.quadrature_order(), Some(4));
        assert_eq!(key_a.geometry_word_count(), 6);
    }


    #[test]
    fn input_channel_basis_aggregates_geometry_rows_and_matches_direct_sum() {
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
        let elements = vec![
            element("P2L-inner", "p2l", 1.0),
            element("P2L-outer", "p2l", 1.1),
            element("F1A", "f1a", 1.5),
        ];
        let conventions = HashMap::from([
            ("p2l".to_string(), CoilCurrentConvention::TotalKiloampereTurns),
            ("f1a".to_string(), CoilCurrentConvention::TotalKiloampereTurns),
        ]);
        let weights = [Some(0.7), Some(0.3), Some(1.0)];
        let radii = [0.7, 0.8];
        let heights = [-0.3, 0.3];
        let basis = InputChannelPsiBasis::from_rectangular_input_channels(
            &elements,
            &conventions,
            &weights,
            &radii,
            &heights,
            4,
        )
        .unwrap();

        assert_eq!(basis.input_columns(), &["p2l".to_string(), "f1a".to_string()]);
        assert_eq!(basis.channel_count(), 2);
        assert_eq!(basis.element_count(), 3);
        assert_eq!(basis.grid_shape(), (2, 2));
        assert_eq!(basis.response_payload_bytes(), 2 * 2 * 2 * 8);

        let currents = [90.0, -55.0];
        let actual = basis.apply_one(&currents).unwrap();
        let direct_coils = [
            RectangularCoil {
                center_r_m: 1.0,
                center_z_m: 0.0,
                width_m: 0.02,
                height_m: 0.02,
                ampere_turns: 63_000.0,
                angle1_deg: 0.0,
                angle2_deg: 0.0,
            },
            RectangularCoil {
                center_r_m: 1.1,
                center_z_m: 0.0,
                width_m: 0.02,
                height_m: 0.02,
                ampere_turns: 27_000.0,
                angle1_deg: 0.0,
                angle2_deg: 0.0,
            },
            RectangularCoil {
                center_r_m: 1.5,
                center_z_m: 0.0,
                width_m: 0.02,
                height_m: 0.02,
                ampere_turns: -55_000.0,
                angle1_deg: 0.0,
                angle2_deg: 0.0,
            },
        ];
        for (zi, z) in heights.iter().enumerate() {
            for (ri, r) in radii.iter().enumerate() {
                let expected = direct_coils
                    .iter()
                    .map(|coil| rectangular_coil_psi_wb_per_rad(*r, *z, *coil, 4).unwrap())
                    .sum::<f64>();
                assert!((actual[zi][ri] - expected).abs() < 1.0e-12 * expected.abs().max(1.0));
            }
        }
    }

    #[test]
    fn input_channel_basis_preserves_source_order_for_frame_histories() {
        let elements = vec![
            CoilGeometryElement {
                coil_name: "coil-b".to_string(), input_column: "B".to_string(),
                center_r_m: 1.0, center_z_m: 0.0, width_m: 0.02, height_m: 0.02,
                angle1_deg: 0.0, angle2_deg: 0.0,
            },
            CoilGeometryElement {
                coil_name: "coil-a".to_string(), input_column: "A".to_string(),
                center_r_m: 1.3, center_z_m: 0.0, width_m: 0.02, height_m: 0.02,
                angle1_deg: 0.0, angle2_deg: 0.0,
            },
        ];
        let conventions = HashMap::from([
            ("A".to_string(), CoilCurrentConvention::TotalKiloampereTurns),
            ("B".to_string(), CoilCurrentConvention::TotalKiloampereTurns),
        ]);
        let basis = InputChannelPsiBasis::from_rectangular_input_channels(
            &elements,
            &conventions,
            &[Some(1.0), Some(1.0)],
            &[0.6],
            &[0.0],
            2,
        )
        .unwrap();
        assert_eq!(basis.input_columns(), &["B".to_string(), "A".to_string()]);
        let history = basis.apply_history(&[vec![10.0, 0.0], vec![0.0, 10.0]]).unwrap();
        assert_eq!(history.len(), 2);
        assert_ne!(history[0][0][0], history[1][0][0]);
    }

    #[test]
    fn input_channel_basis_cache_key_tracks_allocation_and_excludes_dynamic_current() {
        let elements = vec![
            CoilGeometryElement {
                coil_name: "turn-a".to_string(), input_column: "P2".to_string(),
                center_r_m: 1.0, center_z_m: 0.0, width_m: 0.02, height_m: 0.02,
                angle1_deg: 0.0, angle2_deg: 0.0,
            },
            CoilGeometryElement {
                coil_name: "turn-b".to_string(), input_column: "P2".to_string(),
                center_r_m: 1.1, center_z_m: 0.0, width_m: 0.02, height_m: 0.02,
                angle1_deg: 0.0, angle2_deg: 0.0,
            },
        ];
        let conventions = HashMap::from([(
            "P2".to_string(),
            CoilCurrentConvention::TotalKiloampereTurns,
        )]);
        let key_a = InputChannelPsiBasis::from_rectangular_input_channels(
            &elements, &conventions, &[Some(0.5), Some(0.5)], &[0.7], &[0.0], 4,
        )
        .unwrap()
        .cache_key()
        .clone();
        let key_changed_allocation = InputChannelPsiBasis::from_rectangular_input_channels(
            &elements, &conventions, &[Some(0.4), Some(0.6)], &[0.7], &[0.0], 4,
        )
        .unwrap()
        .cache_key()
        .clone();

        assert_ne!(key_a, key_changed_allocation);
        assert_eq!(
            key_a.kernel_id(),
            "rectangular-input-channel-psi-wb-per-rad-per-kilo-v1",
        );
        assert_eq!(key_a.input_columns(), &["P2".to_string()]);
        assert_eq!(key_a.quadrature_order(), 4);
        assert_eq!(key_a.geometry_word_count(), 12);
        assert_eq!(key_a.allocation_word_count(), 2);
    }

    #[test]
    fn input_channel_basis_rejects_missing_conventions_and_wrong_current_vector() {
        let element = CoilGeometryElement {
            coil_name: "coil-a".to_string(),
            input_column: "A".to_string(),
            center_r_m: 1.0,
            center_z_m: 0.0,
            width_m: 0.02,
            height_m: 0.02,
            angle1_deg: 0.0,
            angle2_deg: 0.0,
        };
        assert!(InputChannelPsiBasis::from_rectangular_input_channels(
            &[element.clone()],
            &HashMap::new(),
            &[Some(1.0)],
            &[0.7],
            &[0.0],
            4,
        )
        .is_err());

        let conventions = HashMap::from([(
            "A".to_string(),
            CoilCurrentConvention::TotalKiloampereTurns,
        )]);
        let basis = InputChannelPsiBasis::from_rectangular_input_channels(
            &[element],
            &conventions,
            &[Some(1.0)],
            &[0.7],
            &[0.0],
            4,
        )
        .unwrap();
        assert!(basis.apply_one(&[]).is_err());
        assert!(basis.apply_one(&[f64::NAN]).is_err());
    }

}
