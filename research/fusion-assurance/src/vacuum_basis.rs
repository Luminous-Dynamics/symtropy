//! Precomputed geometry-only vacuum response bases.
//!
//! Coil geometry is fixed across EFIT frames. Computing every Green function
//! for every time slice repeats the same expensive elliptic-integral work.
//! This module separates the static response of each coil (Wb/rad per A-turn at
//! each grid point) from the dynamic current history, so one geometry build
//! can be reused across all frames of a shot.

use crate::circular_coil::{circular_loop_psi_wb_per_rad, CircularLoop};
use crate::rectangular_coil::{rectangular_coil_psi_wb_per_rad, RectangularCoil};
use crate::ModelError;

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

}
