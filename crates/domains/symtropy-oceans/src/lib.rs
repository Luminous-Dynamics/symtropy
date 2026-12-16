// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Conservative finite-volume reference operators for Symtropy Oceans.
//! This implementation is deliberately one-dimensional and scalar.

#![forbid(unsafe_code)]

use core::fmt;

/// Errors returned by the finite-volume reference operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OceanError {
    TooFewEdges,
    NonFiniteInput,
    InvalidEdges,
    CellCountMismatch,
    FaceFluxCountMismatch,
    SourceCountMismatch,
    DomainMismatch,
    InvalidEndpointTolerance,
    InvalidTimeStep,
    NonFiniteResult,
}

impl fmt::Display for OceanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::TooFewEdges => "a partition needs at least two edges",
            Self::NonFiniteInput => "input contains a non-finite value",
            Self::InvalidEdges => "edges must define finite, strictly increasing cells",
            Self::CellCountMismatch => "cell values do not match the partition",
            Self::FaceFluxCountMismatch => "face fluxes need cell_count + 1 entries",
            Self::SourceCountMismatch => "source rates do not match the partition",
            Self::DomainMismatch => "source and target partitions cover different domains",
            Self::InvalidEndpointTolerance => "endpoint tolerance must be finite and non-negative",
            Self::InvalidTimeStep => "time step must be finite and positive",
            Self::NonFiniteResult => "the operation produced a non-finite result",
        };
        f.write_str(message)
    }
}

impl std::error::Error for OceanError {}

/// Inventory and residual diagnostics from conservative remapping.
#[derive(Debug, Clone, PartialEq)]
pub struct RemapReport {
    pub values: Vec<f64>,
    pub source_inventory: f64,
    pub target_inventory: f64,
    pub absolute_residual: f64,
}

/// Inventory diagnostics from one finite-volume update.
#[derive(Debug, Clone, PartialEq)]
pub struct StepReport {
    pub values: Vec<f64>,
    pub inventory_before: f64,
    pub inventory_after: f64,
    /// Positive when net material enters through the domain boundaries.
    pub boundary_exchange: f64,
    pub source_exchange: f64,
    pub closure_residual: f64,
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

fn validate_edges(edges: &[f64]) -> Result<(), OceanError> {
    if edges.len() < 2 {
        return Err(OceanError::TooFewEdges);
    }
    if edges.iter().any(|edge| !edge.is_finite()) {
        return Err(OceanError::NonFiniteInput);
    }
    for pair in edges.windows(2) {
        let width = pair[1] - pair[0];
        if !width.is_finite() || width <= 0.0 {
            return Err(OceanError::InvalidEdges);
        }
    }
    Ok(())
}

fn validate_values(edges: &[f64], values: &[f64]) -> Result<(), OceanError> {
    if values.len() != edges.len() - 1 {
        return Err(OceanError::CellCountMismatch);
    }
    if values.iter().any(|value| !value.is_finite()) {
        return Err(OceanError::NonFiniteInput);
    }
    Ok(())
}

/// Integrate cell-average values over a one-dimensional partition.
pub fn inventory(edges: &[f64], values: &[f64]) -> Result<f64, OceanError> {
    validate_edges(edges)?;
    validate_values(edges, values)?;
    let mut sum = CompensatedSum::default();
    for (value, pair) in values.iter().zip(edges.windows(2)) {
        sum.add(value * (pair[1] - pair[0]));
    }
    let result = sum.value();
    if result.is_finite() {
        Ok(result)
    } else {
        Err(OceanError::NonFiniteResult)
    }
}

/// Remap piecewise-constant cell averages to another partition conservatively.
///
/// Both partitions must cover the same domain. Endpoint tolerance is an
/// absolute coordinate tolerance used only to canonicalize the two outer
/// target endpoints. Interior target edges are never altered.
pub fn conservative_remap(
    source_edges: &[f64],
    source_values: &[f64],
    target_edges: &[f64],
    endpoint_tolerance: f64,
) -> Result<RemapReport, OceanError> {
    validate_edges(source_edges)?;
    validate_values(source_edges, source_values)?;
    validate_edges(target_edges)?;
    if !endpoint_tolerance.is_finite() || endpoint_tolerance < 0.0 {
        return Err(OceanError::InvalidEndpointTolerance);
    }

    let source_left = source_edges[0];
    let source_right = source_edges[source_edges.len() - 1];
    if (source_left - target_edges[0]).abs() > endpoint_tolerance
        || (source_right - target_edges[target_edges.len() - 1]).abs() > endpoint_tolerance
    {
        return Err(OceanError::DomainMismatch);
    }

    let mut canonical_target = target_edges.to_vec();
    let last = canonical_target.len() - 1;
    canonical_target[0] = source_left;
    canonical_target[last] = source_right;
    validate_edges(&canonical_target)?;

    let source_inventory = inventory(source_edges, source_values)?;
    let mut target_values = Vec::with_capacity(canonical_target.len() - 1);
    let mut source_index = 0usize;

    for target_pair in canonical_target.windows(2) {
        let left = target_pair[0];
        let right = target_pair[1];
        let width = right - left;

        while source_index + 1 < source_edges.len()
            && source_edges[source_index + 1] <= left
        {
            source_index += 1;
        }

        let mut overlap_sum = CompensatedSum::default();
        let mut index = source_index;
        while index < source_values.len() && source_edges[index] < right {
            let overlap_left = left.max(source_edges[index]);
            let overlap_right = right.min(source_edges[index + 1]);
            if overlap_right > overlap_left {
                overlap_sum.add(source_values[index] * (overlap_right - overlap_left));
            }
            index += 1;
        }

        let average = overlap_sum.value() / width;
        if !average.is_finite() {
            return Err(OceanError::NonFiniteResult);
        }
        target_values.push(average);
    }

    let target_inventory = inventory(&canonical_target, &target_values)?;
    let absolute_residual = (target_inventory - source_inventory).abs();
    if !absolute_residual.is_finite() {
        return Err(OceanError::NonFiniteResult);
    }
    Ok(RemapReport {
        values: target_values,
        source_inventory,
        target_inventory,
        absolute_residual,
    })
}

/// Advance cell averages using signed face fluxes and optional source rates.
///
/// Face flux is positive in the increasing-coordinate direction. A source
/// rate, when supplied, is per unit coordinate length per unit time. All
/// cell_count + 1 face fluxes are mandatory, including boundary faces.
pub fn advance_conservative_1d(
    edges: &[f64],
    values: &[f64],
    face_fluxes: &[f64],
    source_rates: Option<&[f64]>,
    dt: f64,
) -> Result<StepReport, OceanError> {
    validate_edges(edges)?;
    validate_values(edges, values)?;
    let cells = values.len();
    if face_fluxes.len() != cells + 1 {
        return Err(OceanError::FaceFluxCountMismatch);
    }
    if face_fluxes.iter().any(|flux| !flux.is_finite()) {
        return Err(OceanError::NonFiniteInput);
    }
    if !dt.is_finite() || dt <= 0.0 {
        return Err(OceanError::InvalidTimeStep);
    }
    if let Some(sources) = source_rates {
        if sources.len() != cells {
            return Err(OceanError::SourceCountMismatch);
        }
        if sources.iter().any(|source| !source.is_finite()) {
            return Err(OceanError::NonFiniteInput);
        }
    }

    let inventory_before = inventory(edges, values)?;
    let source_exchange = match source_rates {
        Some(sources) => dt * inventory(edges, sources)?,
        None => 0.0,
    };
    let boundary_exchange = dt * (face_fluxes[0] - face_fluxes[cells]);
    if !source_exchange.is_finite() || !boundary_exchange.is_finite() {
        return Err(OceanError::NonFiniteResult);
    }

    let mut updated = Vec::with_capacity(cells);
    for index in 0..cells {
        let width = edges[index + 1] - edges[index];
        let source = source_rates.map_or(0.0, |sources| sources[index]);
        let next = values[index]
            - dt * (face_fluxes[index + 1] - face_fluxes[index]) / width
            + dt * source;
        if !next.is_finite() {
            return Err(OceanError::NonFiniteResult);
        }
        updated.push(next);
    }

    let inventory_after = inventory(edges, &updated)?;
    let expected = inventory_before + boundary_exchange + source_exchange;
    let closure_residual = inventory_after - expected;
    if !expected.is_finite() || !closure_residual.is_finite() {
        return Err(OceanError::NonFiniteResult);
    }
    Ok(StepReport {
        values: updated,
        inventory_before,
        inventory_after,
        boundary_exchange,
        source_exchange,
        closure_residual,
    })
}
