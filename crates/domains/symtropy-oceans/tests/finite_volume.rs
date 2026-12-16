// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

use symtropy_oceans::{
    OceanError, advance_conservative_1d, conservative_remap, inventory,
};

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "actual={actual:.16e}, expected={expected:.16e}, tolerance={tolerance:.3e}"
    );
}

#[test]
fn remap_identity_preserves_values_and_inventory() {
    let edges = [0.0, 0.25, 1.0, 2.0];
    let values = [3.0, -2.0, 5.0];
    let report = conservative_remap(&edges, &values, &edges, 0.0).unwrap();
    assert_eq!(report.values, values);
    close(report.source_inventory, report.target_inventory, 1e-14);
    close(report.absolute_residual, 0.0, 1e-14);
}

#[test]
fn remap_non_aligned_partition_conserves_integral() {
    let source_edges = [0.0, 1.0, 2.0];
    let source_values = [2.0, 4.0];
    let target_edges = [0.0, 0.5, 1.0, 1.5, 2.0];
    let report = conservative_remap(
        &source_edges,
        &source_values,
        &target_edges,
        0.0,
    )
    .unwrap();
    assert_eq!(report.values, vec![2.0, 2.0, 4.0, 4.0]);
    close(report.absolute_residual, 0.0, 1e-14);
}

#[test]
fn remap_coarsening_uses_overlap_weighted_average() {
    let source_edges = [0.0, 0.25, 1.0, 2.0];
    let source_values = [4.0, 2.0, 8.0];
    let target_edges = [0.0, 1.0, 2.0];
    let report = conservative_remap(
        &source_edges,
        &source_values,
        &target_edges,
        0.0,
    )
    .unwrap();
    close(report.values[0], 2.5, 1e-14);
    close(report.values[1], 8.0, 1e-14);
    close(report.absolute_residual, 0.0, 1e-14);
}

fn partition(seed: u64, cells: usize) -> Vec<f64> {
    let mut state = seed;
    let mut widths = Vec::with_capacity(cells);
    for _ in 0..cells {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let unit = ((state >> 32) as u32) as f64 / u32::MAX as f64;
        widths.push(0.05 + unit);
    }
    let total: f64 = widths.iter().sum();
    let mut edges = Vec::with_capacity(cells + 1);
    edges.push(0.0);
    let mut position = 0.0;
    for width in widths {
        position += width / total;
        edges.push(position);
    }
    *edges.last_mut().unwrap() = 1.0;
    edges
}

#[test]
fn deterministic_randomized_partitions_conserve_inventory() {
    for case in 0..100u64 {
        let source_cells = 2 + (case as usize % 13);
        let target_cells = 3 + ((case as usize * 7) % 11);
        let source_edges = partition(case + 17, source_cells);
        let target_edges = partition(case + 991, target_cells);
        let source_values: Vec<f64> = (0..source_cells)
            .map(|index| ((index as f64 * 0.37) + case as f64 * 0.13).sin() * 3.0)
            .collect();
        let report = conservative_remap(
            &source_edges,
            &source_values,
            &target_edges,
            1e-12,
        )
        .unwrap();
        assert!(
            report.absolute_residual <= 2e-12,
            "case={case}, residual={}",
            report.absolute_residual
        );
    }
}

#[test]
fn remap_canonicalizes_outer_endpoints_within_tolerance() {
    let source_edges = [0.0, 0.5, 1.0];
    let source_values = [1.0, 3.0];
    let target_edges = [-1e-12, 0.25, 0.75, 1.0 + 1e-12];
    let report = conservative_remap(
        &source_edges,
        &source_values,
        &target_edges,
        2e-12,
    )
    .unwrap();
    close(report.absolute_residual, 0.0, 1e-14);
}

#[test]
fn remap_rejects_domain_mismatch() {
    let error =
        conservative_remap(&[0.0, 1.0], &[1.0], &[0.0, 1.1], 1e-12).unwrap_err();
    assert_eq!(error, OceanError::DomainMismatch);
}

#[test]
fn remap_rejects_invalid_edges_and_value_counts() {
    assert_eq!(
        conservative_remap(&[0.0, 0.0], &[1.0], &[0.0, 1.0], 0.0).unwrap_err(),
        OceanError::InvalidEdges
    );
    assert_eq!(
        conservative_remap(&[0.0, 1.0, 2.0], &[1.0], &[0.0, 2.0], 0.0).unwrap_err(),
        OceanError::CellCountMismatch
    );
    assert_eq!(
        inventory(&[0.0], &[]).unwrap_err(),
        OceanError::TooFewEdges
    );
}

#[test]
fn remap_rejects_non_finite_values_and_bad_tolerance() {
    assert_eq!(
        conservative_remap(&[0.0, 1.0], &[f64::NAN], &[0.0, 1.0], 0.0).unwrap_err(),
        OceanError::NonFiniteInput
    );
    assert_eq!(
        conservative_remap(&[0.0, 1.0], &[1.0], &[0.0, 1.0], f64::NAN).unwrap_err(),
        OceanError::InvalidEndpointTolerance
    );
}

#[test]
fn internal_fluxes_telescope() {
    let edges = [0.0, 1.0, 2.0];
    let values = [1.0, 0.0];
    let fluxes = [0.0, 1.0, 0.0];
    let report =
        advance_conservative_1d(&edges, &values, &fluxes, None, 0.5).unwrap();
    assert_eq!(report.values, vec![0.5, 0.5]);
    close(report.inventory_before, report.inventory_after, 1e-14);
    close(report.boundary_exchange, 0.0, 1e-14);
    close(report.closure_residual, 0.0, 1e-14);
}

#[test]
fn open_boundary_exchange_is_accounted() {
    let report = advance_conservative_1d(
        &[0.0, 1.0],
        &[2.0],
        &[0.0, 3.0],
        None,
        0.25,
    )
    .unwrap();
    close(report.values[0], 1.25, 1e-14);
    close(report.boundary_exchange, -0.75, 1e-14);
    close(report.inventory_after - report.inventory_before, -0.75, 1e-14);
    close(report.closure_residual, 0.0, 1e-14);
}

#[test]
fn source_exchange_is_accounted() {
    let report = advance_conservative_1d(
        &[0.0, 0.5, 2.0],
        &[1.0, 1.0],
        &[0.0, 0.0, 0.0],
        Some(&[2.0, 2.0]),
        0.5,
    )
    .unwrap();
    assert_eq!(report.values, vec![2.0, 2.0]);
    close(report.source_exchange, 2.0, 1e-14);
    close(report.closure_residual, 0.0, 1e-14);
}

#[test]
fn nonuniform_cells_preserve_declared_budget() {
    let report = advance_conservative_1d(
        &[0.0, 0.2, 1.0, 2.5],
        &[4.0, 2.0, 1.0],
        &[0.3, 0.1, -0.2, -0.4],
        Some(&[0.0, 0.5, -0.25]),
        0.1,
    )
    .unwrap();
    assert!(report.closure_residual.abs() < 1e-12);
}

#[test]
fn rejects_missing_fluxes_invalid_steps_and_incomplete_sources() {
    assert_eq!(
        advance_conservative_1d(&[0.0, 1.0], &[1.0], &[0.0], None, 0.1).unwrap_err(),
        OceanError::FaceFluxCountMismatch
    );
    assert_eq!(
        advance_conservative_1d(
            &[0.0, 1.0],
            &[1.0],
            &[0.0, f64::INFINITY],
            None,
            0.1
        )
        .unwrap_err(),
        OceanError::NonFiniteInput
    );
    assert_eq!(
        advance_conservative_1d(&[0.0, 1.0], &[1.0], &[0.0, 0.0], None, 0.0).unwrap_err(),
        OceanError::InvalidTimeStep
    );
    assert_eq!(
        advance_conservative_1d(
            &[0.0, 1.0],
            &[1.0],
            &[0.0, 0.0],
            Some(&[]),
            0.1
        )
        .unwrap_err(),
        OceanError::SourceCountMismatch
    );
}

#[test]
fn inventory_uses_cell_averages_and_nonuniform_widths() {
    assert!((inventory(&[0.0, 0.5, 2.0], &[2.0, 4.0]).unwrap() - 7.0).abs() < 1e-14);
}
