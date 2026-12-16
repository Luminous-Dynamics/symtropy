// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Two-dimensional oriented cell-complex conservation operators.
//!
//! This is a topology/metric kernel for depth-integrated water transport. It
//! is not a complete C-grid momentum scheme, wetting/drying algorithm, or ocean
//! PDE solver. Face transports are normal transports integrated vertically;
//! multiplying by face length yields volume flow rate.

use core::fmt;

/// Errors from constructing or advancing an oriented 2-D cell complex.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MimeticError {
    EmptyCellSet,
    InvalidCellArea,
    InvalidFaceLength,
    InvalidFaceIncidenceCount,
    InvalidIncidenceSign,
    IncidenceCellOutOfRange,
    DuplicateCellIncidence,
    InteriorIncidenceDoesNotCancel,
    FaceTransportCountMismatch,
    CellDepthCountMismatch,
    NonFiniteInput,
    InvalidTimeStep,
    NegativeWaterDepth,
    NegativeUpdatedWaterDepth,
    NonFiniteResult,
}

impl fmt::Display for MimeticError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::EmptyCellSet => "a cell complex must contain at least one cell",
            Self::InvalidCellArea => "cell areas must be finite and strictly positive",
            Self::InvalidFaceLength => "face lengths must be finite and strictly positive",
            Self::InvalidFaceIncidenceCount => {
                "a face must have one boundary incidence or two interior incidences"
            }
            Self::InvalidIncidenceSign => "cell-face incidence signs must be -1 or +1",
            Self::IncidenceCellOutOfRange => "face incidence references a cell outside the mesh",
            Self::DuplicateCellIncidence => "a face cannot reference the same cell more than once",
            Self::InteriorIncidenceDoesNotCancel => {
                "the two incidences of an interior face must have opposite signs"
            }
            Self::FaceTransportCountMismatch => "one signed normal transport is required per face",
            Self::CellDepthCountMismatch => "water depths must have one value per cell",
            Self::NonFiniteInput => "mesh, state, transport or time input is non-finite",
            Self::InvalidTimeStep => "time step must be finite and strictly positive",
            Self::NegativeWaterDepth => "initial water depth cannot be negative",
            Self::NegativeUpdatedWaterDepth => {
                "the flux update would produce negative water depth; no limiter is applied"
            }
            Self::NonFiniteResult => "the update produced a non-finite inventory or state",
        };
        f.write_str(message)
    }
}

impl std::error::Error for MimeticError {}

/// One signed incidence of a cell on a face.
///
/// sign = -1 is the cell losing positive-oriented transport; sign = +1 is
/// the cell gaining it. An interior face has one of each. A boundary face
/// has one incidence, whose sign declares whether positive transport enters
/// (+1) or leaves (-1) the modelled domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaceIncidence2d {
    pub cell_index: usize,
    pub sign: i8,
}

/// Geometric and topological data for one face.
#[derive(Debug, Clone, PartialEq)]
pub struct OrientedFace2d {
    /// Face length in metres.
    pub length_m: f64,
    /// One incidence for a boundary face; two for an interior face.
    pub incidences: Vec<FaceIncidence2d>,
}

impl OrientedFace2d {
    pub fn boundary(length_m: f64, cell_index: usize, sign: i8) -> Self {
        Self {
            length_m,
            incidences: vec![FaceIncidence2d { cell_index, sign }],
        }
    }

    pub fn interior(length_m: f64, losing_cell: usize, gaining_cell: usize) -> Self {
        Self {
            length_m,
            incidences: vec![
                FaceIncidence2d {
                    cell_index: losing_cell,
                    sign: -1,
                },
                FaceIncidence2d {
                    cell_index: gaining_cell,
                    sign: 1,
                },
            ],
        }
    }
}

/// Minimal oriented 2-D cell complex with explicit cell areas and face lengths.
///
/// Constructor validation ensures every face is either a boundary face with
/// one incidence or an interior face with two distinct, oppositely-signed
/// incidences. It does not prove that supplied coordinates form a valid
/// polygonal tessellation; geometric embedding and metric consistency remain
/// a separate mesh-import obligation.
#[derive(Debug, Clone, PartialEq)]
pub struct CellComplex2d {
    cell_areas_m2: Vec<f64>,
    faces: Vec<OrientedFace2d>,
}

impl CellComplex2d {
    pub fn new(cell_areas_m2: Vec<f64>, faces: Vec<OrientedFace2d>) -> Result<Self, MimeticError> {
        if cell_areas_m2.is_empty() {
            return Err(MimeticError::EmptyCellSet);
        }
        if cell_areas_m2
            .iter()
            .any(|area| !area.is_finite() || *area <= 0.0)
        {
            return Err(MimeticError::InvalidCellArea);
        }

        for face in &faces {
            if !face.length_m.is_finite() || face.length_m <= 0.0 {
                return Err(MimeticError::InvalidFaceLength);
            }
            if !(1..=2).contains(&face.incidences.len()) {
                return Err(MimeticError::InvalidFaceIncidenceCount);
            }

            let mut seen = Vec::with_capacity(face.incidences.len());
            for incidence in &face.incidences {
                if incidence.sign != -1 && incidence.sign != 1 {
                    return Err(MimeticError::InvalidIncidenceSign);
                }
                if incidence.cell_index >= cell_areas_m2.len() {
                    return Err(MimeticError::IncidenceCellOutOfRange);
                }
                if seen.contains(&incidence.cell_index) {
                    return Err(MimeticError::DuplicateCellIncidence);
                }
                seen.push(incidence.cell_index);
            }
            if face.incidences.len() == 2 && face.incidences[0].sign + face.incidences[1].sign != 0
            {
                return Err(MimeticError::InteriorIncidenceDoesNotCancel);
            }
        }

        Ok(Self {
            cell_areas_m2,
            faces,
        })
    }

    pub fn cell_count(&self) -> usize {
        self.cell_areas_m2.len()
    }

    pub fn face_count(&self) -> usize {
        self.faces.len()
    }

    pub fn cell_areas_m2(&self) -> &[f64] {
        &self.cell_areas_m2
    }

    pub fn faces(&self) -> &[OrientedFace2d] {
        &self.faces
    }
}

#[derive(Debug, Default, Clone, Copy)]
struct CompensatedSum {
    sum: f64,
    correction: f64,
}

impl CompensatedSum {
    fn add(&mut self, value: f64) {
        let adjusted = value - self.correction;
        let next = self.sum + adjusted;
        self.correction = (next - self.sum) - adjusted;
        self.sum = next;
    }

    fn value(self) -> f64 {
        self.sum
    }
}

/// Conservation diagnostics from one 2-D depth-integrated water update.
#[derive(Debug, Clone, PartialEq)]
pub struct MimeticStepReport2d {
    pub water_depths_after_m: Vec<f64>,
    pub inventory_before_m3: f64,
    pub inventory_after_m3: f64,
    /// Net water entering through one-incidence boundary faces.
    pub boundary_exchange_m3: f64,
    /// after - before - boundary_exchange; internal face transports cancel.
    pub closure_residual_m3: f64,
}

/// Advance depth-integrated water on an oriented 2-D cell complex.
///
/// face_transport_m2_per_s is the signed vertically-integrated normal water
/// transport per unit horizontal face length. The oriented face length converts
/// it to volume flow rate (m3/s). The incidence signs then distribute that
/// transfer conservatively to incident cells.
///
/// Positive transport contributes sign * transport * face_length * dt to a
/// cell's volume. Internal faces have opposite signs and cancel globally.
/// Boundary faces contribute to the reported net external exchange.
///
/// Negative updated depths are rejected, not clipped or redistributed. This
/// operator provides no positivity-preserving flux limiter.
pub fn advance_mimetic_2d(
    mesh: &CellComplex2d,
    water_depths_m: &[f64],
    face_transport_m2_per_s: &[f64],
    dt_seconds: f64,
) -> Result<MimeticStepReport2d, MimeticError> {
    if water_depths_m.len() != mesh.cell_count() {
        return Err(MimeticError::CellDepthCountMismatch);
    }
    if water_depths_m.iter().any(|depth| !depth.is_finite()) {
        return Err(MimeticError::NonFiniteInput);
    }
    if water_depths_m.iter().any(|depth| *depth < 0.0) {
        return Err(MimeticError::NegativeWaterDepth);
    }
    if face_transport_m2_per_s.len() != mesh.face_count() {
        return Err(MimeticError::FaceTransportCountMismatch);
    }
    if face_transport_m2_per_s
        .iter()
        .any(|transport| !transport.is_finite())
    {
        return Err(MimeticError::NonFiniteInput);
    }
    if !dt_seconds.is_finite() || dt_seconds <= 0.0 {
        return Err(MimeticError::InvalidTimeStep);
    }

    let mut before = CompensatedSum::default();
    for (depth, area) in water_depths_m.iter().zip(&mesh.cell_areas_m2) {
        before.add(depth * area);
    }
    let inventory_before_m3 = before.value();
    if !inventory_before_m3.is_finite() {
        return Err(MimeticError::NonFiniteResult);
    }

    let mut cell_deltas = vec![CompensatedSum::default(); mesh.cell_count()];
    let mut boundary_exchange = CompensatedSum::default();

    for (face, transport) in mesh.faces.iter().zip(face_transport_m2_per_s) {
        let transfer_m3 = transport * face.length_m * dt_seconds;
        if !transfer_m3.is_finite() {
            return Err(MimeticError::NonFiniteResult);
        }

        if face.incidences.len() == 1 {
            boundary_exchange.add(f64::from(face.incidences[0].sign) * transfer_m3);
        }
        for incidence in &face.incidences {
            cell_deltas[incidence.cell_index].add(f64::from(incidence.sign) * transfer_m3);
        }
    }

    let boundary_exchange_m3 = boundary_exchange.value();
    if !boundary_exchange_m3.is_finite() {
        return Err(MimeticError::NonFiniteResult);
    }

    let mut updated_depths = Vec::with_capacity(mesh.cell_count());
    let mut after = CompensatedSum::default();
    for (index, area) in mesh.cell_areas_m2.iter().enumerate() {
        let volume_before = water_depths_m[index] * area;
        let volume_after = volume_before + cell_deltas[index].value();
        if !volume_after.is_finite() {
            return Err(MimeticError::NonFiniteResult);
        }
        if volume_after < 0.0 {
            return Err(MimeticError::NegativeUpdatedWaterDepth);
        }
        let depth_after = volume_after / area;
        if !depth_after.is_finite() || depth_after < 0.0 {
            return Err(MimeticError::NonFiniteResult);
        }
        updated_depths.push(depth_after);
        after.add(volume_after);
    }

    let inventory_after_m3 = after.value();
    let closure_residual_m3 = inventory_after_m3 - inventory_before_m3 - boundary_exchange_m3;
    if !inventory_after_m3.is_finite() || !closure_residual_m3.is_finite() {
        return Err(MimeticError::NonFiniteResult);
    }

    Ok(MimeticStepReport2d {
        water_depths_after_m: updated_depths,
        inventory_before_m3,
        inventory_after_m3,
        boundary_exchange_m3,
        closure_residual_m3,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "actual={actual:.16e}, expected={expected:.16e}, tolerance={tolerance:.3e}"
        );
    }

    fn grid_2x2() -> CellComplex2d {
        CellComplex2d::new(
            vec![1.0; 4],
            vec![
                OrientedFace2d::interior(1.0, 0, 1),
                OrientedFace2d::interior(1.0, 2, 3),
                OrientedFace2d::interior(1.0, 0, 2),
                OrientedFace2d::interior(1.0, 1, 3),
                OrientedFace2d::boundary(1.0, 0, -1),
                OrientedFace2d::boundary(1.0, 1, -1),
                OrientedFace2d::boundary(1.0, 2, 1),
                OrientedFace2d::boundary(1.0, 3, 1),
            ],
        )
        .unwrap()
    }

    #[test]
    fn internal_face_transfers_telescope_on_nonuniform_state() {
        let mesh = grid_2x2();
        let report = advance_mimetic_2d(
            &mesh,
            &[1.0, 0.0, 0.0, 0.0],
            &[0.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            0.5,
        )
        .unwrap();
        close(report.water_depths_after_m[0], 0.9, 1e-14);
        close(report.water_depths_after_m[1], 0.1, 1e-14);
        close(report.inventory_after_m3, report.inventory_before_m3, 1e-14);
        close(report.boundary_exchange_m3, 0.0, 1e-14);
        close(report.closure_residual_m3, 0.0, 1e-14);
    }

    #[test]
    fn boundary_faces_account_for_net_external_exchange() {
        let mesh = CellComplex2d::new(
            vec![2.0],
            vec![
                OrientedFace2d::boundary(2.0, 0, 1),
                OrientedFace2d::boundary(1.0, 0, -1),
            ],
        )
        .unwrap();
        let report = advance_mimetic_2d(&mesh, &[1.0], &[0.5, 0.2], 2.0).unwrap();
        close(report.inventory_before_m3, 2.0, 1e-14);
        close(report.boundary_exchange_m3, 1.6, 1e-14);
        close(report.inventory_after_m3, 3.6, 1e-14);
        close(report.water_depths_after_m[0], 1.8, 1e-14);
        close(report.closure_residual_m3, 0.0, 1e-14);
    }

    #[test]
    fn periodic_cycle_preserves_constant_state() {
        let mesh = CellComplex2d::new(
            vec![3.0; 4],
            vec![
                OrientedFace2d::interior(2.0, 0, 1),
                OrientedFace2d::interior(2.0, 1, 3),
                OrientedFace2d::interior(2.0, 3, 2),
                OrientedFace2d::interior(2.0, 2, 0),
            ],
        )
        .unwrap();
        let report = advance_mimetic_2d(&mesh, &[1.25; 4], &[0.4; 4], 0.75).unwrap();
        assert_eq!(report.water_depths_after_m, vec![1.25; 4]);
        close(report.closure_residual_m3, 0.0, 1e-13);
    }

    #[test]
    fn reversing_face_orientation_and_transport_preserves_solution() {
        let mesh = grid_2x2();
        let reversed_faces = mesh
            .faces()
            .iter()
            .map(|face| OrientedFace2d {
                length_m: face.length_m,
                incidences: face
                    .incidences
                    .iter()
                    .map(|incidence| FaceIncidence2d {
                        cell_index: incidence.cell_index,
                        sign: -incidence.sign,
                    })
                    .collect(),
            })
            .collect();
        let reversed_mesh =
            CellComplex2d::new(mesh.cell_areas_m2().to_vec(), reversed_faces).unwrap();
        let fluxes = [0.1, -0.2, 0.3, -0.4, 0.05, -0.06, 0.07, -0.08];
        let reversed_fluxes = fluxes.map(|flux| -flux);
        let state = [1.0, 0.8, 0.7, 0.9];
        let original = advance_mimetic_2d(&mesh, &state, &fluxes, 0.1).unwrap();
        let reversed = advance_mimetic_2d(&reversed_mesh, &state, &reversed_fluxes, 0.1).unwrap();
        assert_eq!(original.water_depths_after_m, reversed.water_depths_after_m);
        assert_eq!(original.boundary_exchange_m3, reversed.boundary_exchange_m3);
        assert_eq!(original.closure_residual_m3, reversed.closure_residual_m3);
    }

    #[test]
    fn face_permutation_with_matching_flux_permutation_preserves_solution() {
        let mesh = grid_2x2();
        let fluxes = [0.1, -0.2, 0.3, -0.4, 0.05, -0.06, 0.07, -0.08];
        let permutation = [7, 2, 5, 0, 6, 1, 4, 3];
        let permuted_faces = permutation
            .iter()
            .map(|index| mesh.faces()[*index].clone())
            .collect();
        let permuted_fluxes = permutation.map(|index| fluxes[index]);
        let permuted = CellComplex2d::new(mesh.cell_areas_m2().to_vec(), permuted_faces).unwrap();
        let state = [1.0, 0.8, 0.7, 0.9];
        let original = advance_mimetic_2d(&mesh, &state, &fluxes, 0.1).unwrap();
        let reordered = advance_mimetic_2d(&permuted, &state, &permuted_fluxes, 0.1).unwrap();
        for (actual, expected) in original
            .water_depths_after_m
            .iter()
            .zip(&reordered.water_depths_after_m)
        {
            close(*actual, *expected, 1e-14);
        }
        close(
            original.boundary_exchange_m3,
            reordered.boundary_exchange_m3,
            1e-14,
        );
    }

    #[test]
    fn cell_permutation_preserves_physical_result() {
        let mesh = grid_2x2();
        let old_to_new = [2usize, 0, 3, 1];
        let mut new_areas = vec![0.0; 4];
        for (old, new) in old_to_new.iter().enumerate() {
            new_areas[*new] = mesh.cell_areas_m2()[old];
        }
        let new_faces = mesh
            .faces()
            .iter()
            .map(|face| OrientedFace2d {
                length_m: face.length_m,
                incidences: face
                    .incidences
                    .iter()
                    .map(|incidence| FaceIncidence2d {
                        cell_index: old_to_new[incidence.cell_index],
                        sign: incidence.sign,
                    })
                    .collect(),
            })
            .collect();
        let permuted_mesh = CellComplex2d::new(new_areas, new_faces).unwrap();
        let state = [1.0, 0.8, 0.7, 0.9];
        let fluxes = [0.1, -0.2, 0.3, -0.4, 0.05, -0.06, 0.07, -0.08];
        let mut permuted_state = vec![0.0; 4];
        for (old, new) in old_to_new.iter().enumerate() {
            permuted_state[*new] = state[old];
        }
        let original = advance_mimetic_2d(&mesh, &state, &fluxes, 0.1).unwrap();
        let permuted = advance_mimetic_2d(&permuted_mesh, &permuted_state, &fluxes, 0.1).unwrap();
        for (old, expected) in original.water_depths_after_m.iter().enumerate() {
            close(
                *expected,
                permuted.water_depths_after_m[old_to_new[old]],
                1e-14,
            );
        }
    }

    #[test]
    fn face_length_is_used_in_the_physical_integral() {
        let mesh =
            CellComplex2d::new(vec![2.0], vec![OrientedFace2d::boundary(3.0, 0, 1)]).unwrap();
        let report = advance_mimetic_2d(&mesh, &[1.0], &[0.2], 0.5).unwrap();
        close(report.boundary_exchange_m3, 0.3, 1e-14);
        close(report.water_depths_after_m[0], 1.15, 1e-14);
    }

    #[test]
    fn nonmanifold_face_is_rejected() {
        let result = CellComplex2d::new(
            vec![1.0; 3],
            vec![OrientedFace2d {
                length_m: 1.0,
                incidences: vec![
                    FaceIncidence2d {
                        cell_index: 0,
                        sign: -1,
                    },
                    FaceIncidence2d {
                        cell_index: 1,
                        sign: 1,
                    },
                    FaceIncidence2d {
                        cell_index: 2,
                        sign: 1,
                    },
                ],
            }],
        );
        assert_eq!(result.unwrap_err(), MimeticError::InvalidFaceIncidenceCount);
    }

    #[test]
    fn invalid_interior_orientation_is_rejected() {
        let result = CellComplex2d::new(
            vec![1.0; 2],
            vec![OrientedFace2d {
                length_m: 1.0,
                incidences: vec![
                    FaceIncidence2d {
                        cell_index: 0,
                        sign: 1,
                    },
                    FaceIncidence2d {
                        cell_index: 1,
                        sign: 1,
                    },
                ],
            }],
        );
        assert_eq!(
            result.unwrap_err(),
            MimeticError::InteriorIncidenceDoesNotCancel
        );
    }

    #[test]
    fn duplicate_incidence_and_out_of_range_cell_are_rejected() {
        let duplicate = CellComplex2d::new(
            vec![1.0],
            vec![OrientedFace2d {
                length_m: 1.0,
                incidences: vec![
                    FaceIncidence2d {
                        cell_index: 0,
                        sign: -1,
                    },
                    FaceIncidence2d {
                        cell_index: 0,
                        sign: 1,
                    },
                ],
            }],
        );
        assert_eq!(duplicate.unwrap_err(), MimeticError::DuplicateCellIncidence);

        let out_of_range = CellComplex2d::new(vec![1.0], vec![OrientedFace2d::boundary(1.0, 1, 1)]);
        assert_eq!(
            out_of_range.unwrap_err(),
            MimeticError::IncidenceCellOutOfRange
        );
    }

    #[test]
    fn degenerate_metrics_and_invalid_signs_are_rejected() {
        assert_eq!(
            CellComplex2d::new(vec![0.0], vec![]).unwrap_err(),
            MimeticError::InvalidCellArea
        );
        assert_eq!(
            CellComplex2d::new(vec![1.0], vec![OrientedFace2d::boundary(0.0, 0, 1)]).unwrap_err(),
            MimeticError::InvalidFaceLength
        );
        assert_eq!(
            CellComplex2d::new(vec![1.0], vec![OrientedFace2d::boundary(1.0, 0, 0)]).unwrap_err(),
            MimeticError::InvalidIncidenceSign
        );
    }

    #[test]
    fn rejects_mismatched_inputs_and_nonpositive_time() {
        let mesh = grid_2x2();
        assert_eq!(
            advance_mimetic_2d(&mesh, &[1.0], &[0.0; 8], 0.1).unwrap_err(),
            MimeticError::CellDepthCountMismatch
        );
        assert_eq!(
            advance_mimetic_2d(&mesh, &[1.0; 4], &[0.0; 7], 0.1).unwrap_err(),
            MimeticError::FaceTransportCountMismatch
        );
        assert_eq!(
            advance_mimetic_2d(&mesh, &[1.0; 4], &[0.0; 8], 0.0).unwrap_err(),
            MimeticError::InvalidTimeStep
        );
        assert_eq!(
            advance_mimetic_2d(&mesh, &[-0.1, 1.0, 1.0, 1.0], &[0.0; 8], 0.1).unwrap_err(),
            MimeticError::NegativeWaterDepth
        );
    }

    #[test]
    fn update_that_would_make_a_cell_negative_is_rejected_not_limited() {
        let mesh =
            CellComplex2d::new(vec![1.0, 1.0], vec![OrientedFace2d::interior(1.0, 0, 1)]).unwrap();
        assert_eq!(
            advance_mimetic_2d(&mesh, &[0.1, 0.0], &[1.0], 0.2).unwrap_err(),
            MimeticError::NegativeUpdatedWaterDepth
        );
    }

    #[test]
    fn deterministic_irregular_graph_closes_to_its_boundary_budget() {
        let cells = 17usize;
        let mut faces = Vec::new();
        for cell in 0..cells {
            faces.push(OrientedFace2d::interior(
                0.75 + (cell as f64 * 0.07),
                cell,
                (cell + 1) % cells,
            ));
        }
        faces.push(OrientedFace2d::boundary(1.25, 0, 1));
        faces.push(OrientedFace2d::boundary(0.9, cells - 1, -1));
        let areas: Vec<f64> = (0..cells).map(|cell| 1.0 + cell as f64 * 0.1).collect();
        let depths: Vec<f64> = (0..cells).map(|cell| 0.5 + cell as f64 * 0.03).collect();
        let transports: Vec<f64> = (0..cells)
            .map(|face| ((face * 13 + 5) as f64).sin() * 0.001)
            .chain([0.002, -0.001])
            .collect();
        let mesh = CellComplex2d::new(areas, faces).unwrap();
        let report = advance_mimetic_2d(&mesh, &depths, &transports, 0.01).unwrap();
        assert!(report.closure_residual_m3.abs() < 1e-12);
        close(
            report.inventory_after_m3 - report.inventory_before_m3,
            report.boundary_exchange_m3,
            1e-12,
        );
    }
}
