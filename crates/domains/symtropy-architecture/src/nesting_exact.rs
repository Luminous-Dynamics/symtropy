// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Bounded exact reference search for axis-aligned rectangular nesting.
//!
//! The search enumerates every placement on a declared Cartesian grid. A
//! completed search proves the optimum for that discretized problem only.
//! Reaching the independent area upper bound additionally proves that count
//! optimal for the continuous rectangular problem. This is a small-instance
//! oracle, not a production-scale cutting-stock optimizer.

use crate::nesting::{
    bottom_left_search, NestingCandidate, NestingPart, NestingRect, NestingRotation,
    NestingStock, PlacedNestingPart,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Exact-grid search result with separate grid and continuous claims.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExactGridNestingReport {
    pub placed: Vec<PlacedNestingPart>,
    pub unplaced_part_ids: Vec<String>,
    pub grid_step_mm: f64,
    pub explored_placements: u64,
    pub placement_limit: u64,
    pub budget_exhausted: bool,
    /// True only when the finite grid search completed or the continuous area
    /// upper bound was attained. The former proves only the grid optimum.
    pub grid_optimum_proven: bool,
    /// True only when the best count reaches a valid continuous area bound.
    pub continuous_optimum_proven: bool,
    pub area_upper_bound: usize,
    pub best_count_upper_bound: usize,
    pub usable_area_mm2: f64,
}

/// Exhaustive branch-and-bound over all allowed grid placements.
///
/// Every stock, margin, kerf, part and exclusion-zone coordinate/dimension
/// must lie on the declared grid. Rotations are restricted to 0 and 90 degrees.
/// The search branches over every remaining part, orientation and grid
/// coordinate; equivalent part shapes are symmetry-reduced.
///
/// A finished search is exact for this discrete model. If the returned count
/// reaches the area bound, it is also optimal for the corresponding continuous
/// axis-aligned rectangle problem. Otherwise no continuous optimality claim is
/// made. Use a finite placement_limit for all untrusted or large inputs.
pub fn exact_grid_search(
    stock: NestingStock,
    parts: Vec<NestingPart>,
    no_cut_zones: Vec<NestingRect>,
    grid_step_mm: f64,
    placement_limit: u64,
) -> Result<ExactGridNestingReport, crate::nesting::NestingValidationIssue> {
    if !grid_step_mm.is_finite() || grid_step_mm <= 0.0 {
        return Err(crate::nesting::NestingValidationIssue {
            code: "invalid_nesting_grid_step",
            path: "grid_step_mm",
            message: "grid step must be finite and strictly positive",
        });
    }

    // Reuse the production validator for stock, requested parts and exclusion
    // regions before applying the additional discretization contract.
    let seed = bottom_left_search(stock, parts.clone(), no_cut_zones.clone())?;

    let mut aligned_values = vec![
        stock.width_mm,
        stock.height_mm,
        stock.edge_margin_mm,
        stock.kerf_mm,
    ];
    for part in &parts {
        aligned_values.extend([part.width_mm, part.height_mm]);
    }
    for zone in &no_cut_zones {
        aligned_values.extend([
            zone.x_mm,
            zone.y_mm,
            zone.width_mm,
            zone.height_mm,
        ]);
    }
    if aligned_values
        .iter()
        .any(|value| !is_grid_aligned(*value, grid_step_mm))
    {
        return Err(crate::nesting::NestingValidationIssue {
            code: "nesting_grid_alignment_required",
            path: "grid_step_mm",
            message: "stock, margin, kerf, part and exclusion-zone dimensions must align to the declared grid",
        });
    }

    let mut best = seed.placed;
    let area_upper_bound = seed.area_upper_bound;
    let mut state = SearchState {
        explored_placements: 0,
        placement_limit,
        budget_exhausted: false,
        area_upper_bound,
        usable_area_mm2: seed.usable_area_mm2,
        grid_step_mm,
        stock,
        parts: &parts,
        no_cut_zones: &no_cut_zones,
    };

    if best.len() < area_upper_bound {
        let mut remaining: Vec<usize> = (0..parts.len()).collect();
        remaining.sort_by(|left, right| {
            let a = &parts[*left];
            let b = &parts[*right];
            (b.width_mm * b.height_mm)
                .total_cmp(&(a.width_mm * a.height_mm))
                .then_with(|| a.id.cmp(&b.id))
        });
        let mut placed = Vec::new();
        search_grid(&mut state, &mut remaining, &mut placed, &mut best);
    }

    best.sort_by(|left, right| left.part.id.cmp(&right.part.id));
    let placed_ids: BTreeSet<&str> = best.iter().map(|item| item.part.id.as_str()).collect();
    let mut unplaced_part_ids: Vec<String> = parts
        .iter()
        .filter(|part| !placed_ids.contains(part.id.as_str()))
        .map(|part| part.id.clone())
        .collect();
    unplaced_part_ids.sort();

    let continuous_optimum_proven = best.len() >= area_upper_bound;
    let grid_optimum_proven = continuous_optimum_proven || !state.budget_exhausted;
    let best_count_upper_bound = if grid_optimum_proven {
        best.len()
    } else {
        area_upper_bound.max(best.len())
    };

    Ok(ExactGridNestingReport {
        placed: best,
        unplaced_part_ids,
        grid_step_mm,
        explored_placements: state.explored_placements,
        placement_limit,
        budget_exhausted: state.budget_exhausted,
        grid_optimum_proven,
        continuous_optimum_proven,
        area_upper_bound,
        best_count_upper_bound,
        usable_area_mm2: state.usable_area_mm2,
    })
}

struct SearchState<'a> {
    explored_placements: u64,
    placement_limit: u64,
    budget_exhausted: bool,
    area_upper_bound: usize,
    usable_area_mm2: f64,
    grid_step_mm: f64,
    stock: NestingStock,
    parts: &'a [NestingPart],
    no_cut_zones: &'a [NestingRect],
}

fn search_grid(
    state: &mut SearchState<'_>,
    remaining: &mut Vec<usize>,
    placed: &mut Vec<PlacedNestingPart>,
    best: &mut Vec<PlacedNestingPart>,
) {
    if placed.len() > best.len() {
        *best = placed.clone();
    }
    if best.len() >= state.area_upper_bound || remaining.is_empty() {
        return;
    }

    let placed_area: f64 = placed
        .iter()
        .map(|item| item.part.width_mm * item.part.height_mm)
        .sum();
    let minimum_remaining_area = remaining
        .iter()
        .map(|index| {
            let part = &state.parts[*index];
            part.width_mm * part.height_mm
        })
        .fold(f64::INFINITY, f64::min);
    let free_area = (state.usable_area_mm2 - placed_area).max(0.0);
    let additional_area_bound = if minimum_remaining_area.is_finite() {
        ((free_area / minimum_remaining_area) + 1e-9)
            .floor()
            .max(0.0)
            .min(remaining.len() as f64) as usize
    } else {
        0
    };
    if placed.len() + additional_area_bound <= best.len() {
        return;
    }

    // Branch over every possible next part. This explores every subset and
    // ordering; a packing is represented by the sequence in which its parts
    // are added. Shape symmetry avoids factorial duplicates for equal parts.
    let choices = remaining.clone();
    let mut seen_shapes = BTreeSet::new();
    for index in choices {
        let part = state.parts[index].clone();
        let (short_side, long_side) = if part.width_mm <= part.height_mm {
            (part.width_mm, part.height_mm)
        } else {
            (part.height_mm, part.width_mm)
        };
        let shape_key = (
            short_side.to_bits(),
            long_side.to_bits(),
            part.thickness_mm.to_bits(),
        );
        if !seen_shapes.insert(shape_key) {
            continue;
        }

        let Some(position) = remaining.iter().position(|item| *item == index) else {
            continue;
        };
        remaining.remove(position);

        let orientations = if (part.width_mm - part.height_mm).abs() <= 1e-9 {
            [Some(NestingRotation::Deg0), None]
        } else {
            [
                Some(NestingRotation::Deg0),
                Some(NestingRotation::Deg90),
            ]
        };

        for rotation in orientations.into_iter().flatten() {
            let (width, height) = match rotation {
                NestingRotation::Deg0 => (part.width_mm, part.height_mm),
                NestingRotation::Deg90 => (part.height_mm, part.width_mm),
            };
            let x_steps = grid_position_count(
                state.stock.width_mm,
                state.stock.edge_margin_mm,
                width,
                state.grid_step_mm,
            );
            let y_steps = grid_position_count(
                state.stock.height_mm,
                state.stock.edge_margin_mm,
                height,
                state.grid_step_mm,
            );
            if x_steps == 0 || y_steps == 0 {
                continue;
            }

            for y_index in 0..y_steps {
                let y = state.stock.edge_margin_mm + y_index as f64 * state.grid_step_mm;
                for x_index in 0..x_steps {
                    if state.explored_placements >= state.placement_limit {
                        state.budget_exhausted = true;
                        remaining.insert(position, index);
                        return;
                    }
                    state.explored_placements += 1;
                    let x = state.stock.edge_margin_mm + x_index as f64 * state.grid_step_mm;
                    let proposed = PlacedNestingPart {
                        part: part.clone(),
                        x_mm: x,
                        y_mm: y,
                        rotation,
                    };
                    let mut trial = placed.clone();
                    trial.push(proposed.clone());
                    if (NestingCandidate {
                        stock: state.stock,
                        no_cut_zones: state.no_cut_zones.to_vec(),
                        placements: trial,
                    })
                    .validate()
                    .is_err()
                    {
                        continue;
                    }

                    placed.push(proposed);
                    search_grid(state, remaining, placed, best);
                    placed.pop();

                    if state.budget_exhausted || best.len() >= state.area_upper_bound {
                        remaining.insert(position, index);
                        return;
                    }
                }
            }
        }

        remaining.insert(position, index);
        if state.budget_exhausted || best.len() >= state.area_upper_bound {
            return;
        }
    }
}

fn grid_position_count(
    stock_extent: f64,
    margin: f64,
    part_extent: f64,
    step: f64,
) -> usize {
    let available = stock_extent - 2.0 * margin - part_extent;
    if available < -1e-9 {
        return 0;
    }
    let intervals = ((available / step) + 1e-9).floor().max(0.0);
    if intervals >= (usize::MAX - 1) as f64 {
        usize::MAX
    } else {
        intervals as usize + 1
    }
}

fn is_grid_aligned(value: f64, step: f64) -> bool {
    let quotient = value / step;
    quotient.is_finite() && (quotient - quotient.round()).abs() <= 1e-7
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small_stock() -> NestingStock {
        NestingStock {
            width_mm: 10.0,
            height_mm: 10.0,
            thickness_mm: 2.0,
            edge_margin_mm: 0.0,
            kerf_mm: 0.0,
        }
    }

    fn small_part(id: &str, width_mm: f64, height_mm: f64) -> NestingPart {
        NestingPart {
            id: id.to_owned(),
            width_mm,
            height_mm,
            thickness_mm: 2.0,
        }
    }

    #[test]
    fn completed_grid_search_proves_small_instance_optimum() {
        // Two 6x6 squares and one 4x4 square have an area upper bound of
        // three, but no three-piece packing exists in this 10x10 grid.
        let report = exact_grid_search(
            small_stock(),
            vec![
                small_part("large-a", 6.0, 6.0),
                small_part("large-b", 6.0, 6.0),
                small_part("small", 4.0, 4.0),
            ],
            Vec::new(),
            1.0,
            100_000,
        )
        .expect("small exact-grid search");

        assert_eq!(report.placed.len(), 2);
        assert!(report.grid_optimum_proven);
        assert!(!report.continuous_optimum_proven);
        assert!(!report.budget_exhausted);
        assert_eq!(report.area_upper_bound, 3);
        assert_eq!(report.best_count_upper_bound, 2);
        assert!(NestingCandidate {
            stock: small_stock(),
            no_cut_zones: Vec::new(),
            placements: report.placed,
        }
        .validate()
        .is_ok());
    }

    #[test]
    fn budget_exhaustion_never_claims_grid_optimality() {
        let report = exact_grid_search(
            small_stock(),
            vec![
                small_part("large-a", 6.0, 6.0),
                small_part("large-b", 6.0, 6.0),
                small_part("small", 4.0, 4.0),
            ],
            Vec::new(),
            1.0,
            1,
        )
        .expect("budget-limited search");

        assert!(!report.grid_optimum_proven);
        assert!(!report.continuous_optimum_proven);
        assert!(report.budget_exhausted);
        assert!(report.best_count_upper_bound >= report.placed.len());
    }

    #[test]
    fn attaining_area_bound_proves_continuous_count_optimum() {
        let stock = NestingStock {
            width_mm: 1200.0,
            height_mm: 600.0,
            thickness_mm: 100.0,
            edge_margin_mm: 10.0,
            kerf_mm: 5.0,
        };
        let parts = (1..=4)
            .map(|index| NestingPart {
                id: format!("panel-{index}"),
                width_mm: 550.0,
                height_mm: 280.0,
                thickness_mm: 100.0,
            })
            .collect();
        let report = exact_grid_search(stock, parts, Vec::new(), 5.0, 1)
            .expect("area-bound proof");

        assert_eq!(report.placed.len(), 4);
        assert_eq!(report.area_upper_bound, 4);
        assert!(report.grid_optimum_proven);
        assert!(report.continuous_optimum_proven);
        assert_eq!(report.explored_placements, 0);
    }

    #[test]
    fn exclusion_zones_are_applied_to_every_grid_placement() {
        let stock = NestingStock {
            width_mm: 10.0,
            height_mm: 10.0,
            thickness_mm: 2.0,
            edge_margin_mm: 0.0,
            kerf_mm: 0.0,
        };
        let report = exact_grid_search(
            stock,
            vec![small_part("a", 5.0, 10.0), small_part("b", 5.0, 10.0)],
            vec![NestingRect {
                x_mm: 4.0,
                y_mm: 0.0,
                width_mm: 2.0,
                height_mm: 10.0,
            }],
            1.0,
            10_000,
        )
        .expect("no-cut search");

        assert_eq!(report.placed.len(), 1);
        assert!(report.grid_optimum_proven);
        let zone = NestingRect {
            x_mm: 4.0,
            y_mm: 0.0,
            width_mm: 2.0,
            height_mm: 10.0,
        };
        assert!(report.placed.iter().all(|item| {
            let bounds = item.bounds();
            bounds.x_mm + bounds.width_mm <= zone.x_mm
                || bounds.x_mm >= zone.x_mm + zone.width_mm
                || bounds.y_mm + bounds.height_mm <= zone.y_mm
                || bounds.y_mm >= zone.y_mm + zone.height_mm
        }));
    }

    #[test]
    fn off_grid_inputs_are_rejected_instead_of_rounded() {
        let issue = exact_grid_search(
            small_stock(),
            vec![small_part("off-grid", 6.5, 4.0)],
            Vec::new(),
            1.0,
            1_000,
        )
        .expect_err("off-grid dimensions must not be rounded");
        assert_eq!(issue.code, "nesting_grid_alignment_required");
    }

    #[test]
    fn invalid_grid_step_is_rejected() {
        let issue = exact_grid_search(
            small_stock(),
            vec![small_part("a", 1.0, 1.0)],
            Vec::new(),
            0.0,
            100,
        )
        .expect_err("zero grid step must fail");
        assert_eq!(issue.code, "invalid_nesting_grid_step");
    }
}
