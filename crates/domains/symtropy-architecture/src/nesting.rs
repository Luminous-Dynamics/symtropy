// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: Apache-2.0 OR MIT

//! Low-fidelity, axis-aligned rectangular stock-layout validation.
//!
//! This is a deterministic 2D slab screening primitive. It is not an irregular
//! stone nesting optimizer, B-rep kernel, CNC toolpath generator or structural
//! qualification engine. No-cut zones are supplied as already-expanded process
//! exclusion envelopes, including any required tool/structural clearance.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NestingStock {
    pub width_mm: f64,
    pub height_mm: f64,
    pub thickness_mm: f64,
    pub edge_margin_mm: f64,
    pub kerf_mm: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NestingPart {
    pub id: String,
    pub width_mm: f64,
    pub height_mm: f64,
    pub thickness_mm: f64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NestingRotation {
    Deg0,
    Deg90,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NestingRect {
    pub x_mm: f64,
    pub y_mm: f64,
    pub width_mm: f64,
    pub height_mm: f64,
}

impl NestingRect {
    fn right(self) -> f64 {
        self.x_mm + self.width_mm
    }

    fn top(self) -> f64 {
        self.y_mm + self.height_mm
    }

    fn intersects(self, other: Self) -> bool {
        self.x_mm < other.right()
            && self.right() > other.x_mm
            && self.y_mm < other.top()
            && self.top() > other.y_mm
    }

    fn is_finite_positive(self) -> bool {
        self.x_mm.is_finite()
            && self.y_mm.is_finite()
            && self.width_mm.is_finite()
            && self.height_mm.is_finite()
            && self.width_mm > 0.0
            && self.height_mm > 0.0
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlacedNestingPart {
    pub part: NestingPart,
    pub x_mm: f64,
    pub y_mm: f64,
    pub rotation: NestingRotation,
}

impl PlacedNestingPart {
    pub fn bounds(&self) -> NestingRect {
        let (width_mm, height_mm) = match self.rotation {
            NestingRotation::Deg0 => (self.part.width_mm, self.part.height_mm),
            NestingRotation::Deg90 => (self.part.height_mm, self.part.width_mm),
        };

        NestingRect {
            x_mm: self.x_mm,
            y_mm: self.y_mm,
            width_mm,
            height_mm,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NestingCandidate {
    pub stock: NestingStock,
    pub no_cut_zones: Vec<NestingRect>,
    pub placements: Vec<PlacedNestingPart>,
}

impl NestingCandidate {
    pub fn validate(&self) -> Result<(), NestingValidationIssue> {
        let stock = self.stock;
        if !stock.width_mm.is_finite()
            || !stock.height_mm.is_finite()
            || !stock.thickness_mm.is_finite()
            || !stock.edge_margin_mm.is_finite()
            || !stock.kerf_mm.is_finite()
            || stock.width_mm <= 0.0
            || stock.height_mm <= 0.0
            || stock.thickness_mm <= 0.0
            || stock.edge_margin_mm < 0.0
            || stock.kerf_mm < 0.0
            || stock.width_mm <= 2.0 * stock.edge_margin_mm
            || stock.height_mm <= 2.0 * stock.edge_margin_mm
        {
            return Err(NestingValidationIssue::new(
                "invalid_nesting_stock",
                "stock",
                "stock dimensions must be finite and positive, with valid margin and kerf",
            ));
        }

        for zone in &self.no_cut_zones {
            if !zone.is_finite_positive()
                || zone.x_mm < 0.0
                || zone.y_mm < 0.0
                || zone.right() > stock.width_mm
                || zone.top() > stock.height_mm
            {
                return Err(NestingValidationIssue::new(
                    "invalid_no_cut_zone",
                    "no_cut_zones",
                    "no-cut zones must be finite positive rectangles inside stock bounds",
                ));
            }
        }

        let mut part_ids = BTreeSet::new();
        let min_x = stock.edge_margin_mm;
        let min_y = stock.edge_margin_mm;
        let max_x = stock.width_mm - stock.edge_margin_mm;
        let max_y = stock.height_mm - stock.edge_margin_mm;

        let mut placed_bounds = Vec::with_capacity(self.placements.len());
        for placement in &self.placements {
            if placement.part.id.trim().is_empty()
                || !part_ids.insert(placement.part.id.as_str())
            {
                return Err(NestingValidationIssue::new(
                    "invalid_or_duplicate_nesting_part_id",
                    "placements.part.id",
                    "placed part IDs must be non-empty and unique",
                ));
            }

            if !placement.part.width_mm.is_finite()
                || !placement.part.height_mm.is_finite()
                || !placement.part.thickness_mm.is_finite()
                || placement.part.width_mm <= 0.0
                || placement.part.height_mm <= 0.0
                || placement.part.thickness_mm <= 0.0
                || placement.part.thickness_mm > stock.thickness_mm
                || !placement.x_mm.is_finite()
                || !placement.y_mm.is_finite()
            {
                return Err(NestingValidationIssue::new(
                    "invalid_nesting_part",
                    "placements",
                    "part dimensions and coordinates must be finite and positive; thickness must fit stock",
                ));
            }

            let bounds = placement.bounds();
            if bounds.x_mm < min_x
                || bounds.y_mm < min_y
                || bounds.right() > max_x
                || bounds.top() > max_y
            {
                return Err(NestingValidationIssue::new(
                    "nesting_part_outside_margin",
                    "placements",
                    "placed part must remain inside the stock perimeter margin",
                ));
            }

            if self
                .no_cut_zones
                .iter()
                .any(|zone| bounds.intersects(*zone))
            {
                return Err(NestingValidationIssue::new(
                    "nesting_part_intersects_no_cut_zone",
                    "placements",
                    "placed part intersects a declared no-cut exclusion zone",
                ));
            }

            for previous in &placed_bounds {
                let separated_with_kerf = bounds.right() + stock.kerf_mm <= previous.x_mm
                    || previous.right() + stock.kerf_mm <= bounds.x_mm
                    || bounds.top() + stock.kerf_mm <= previous.y_mm
                    || previous.top() + stock.kerf_mm <= bounds.y_mm;

                if !separated_with_kerf {
                    return Err(NestingValidationIssue::new(
                        "nesting_parts_overlap_or_kerf_violation",
                        "placements",
                        "placed parts must not overlap and must maintain the required kerf separation",
                    ));
                }
            }

            placed_bounds.push(bounds);
        }

        Ok(())
    }
}

/// Deterministic bottom-left packing result.
///
/// upper_bound_attained is true only when the placed count reaches a valid
/// area-based upper bound. If false, this heuristic has not proved that its
/// placement count is optimal.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NestingSearchReport {
    pub placed: Vec<PlacedNestingPart>,
    pub unplaced_part_ids: Vec<String>,
    pub usable_area_mm2: f64,
    pub area_upper_bound: usize,
    pub upper_bound_attained: bool,
}

/// Greedy bottom-left baseline for axis-aligned rectangular slab parts.
///
/// Parts are processed by descending area and then stable ID. Candidate
/// coordinates are derived from stock margins, exclusion-zone edges and
/// already placed part edges. This is a deterministic heuristic, not a
/// globally optimal rectangle-packing solver.
pub fn bottom_left_search(
    stock: NestingStock,
    parts: Vec<NestingPart>,
    no_cut_zones: Vec<NestingRect>,
) -> Result<NestingSearchReport, NestingValidationIssue> {
    NestingCandidate {
        stock,
        no_cut_zones: no_cut_zones.clone(),
        placements: Vec::new(),
    }
    .validate()?;

    let mut part_ids = BTreeSet::new();
    for part in &parts {
        if part.id.trim().is_empty() || !part_ids.insert(part.id.as_str()) {
            return Err(NestingValidationIssue::new(
                "invalid_or_duplicate_nesting_part_id",
                "parts.id",
                "requested part IDs must be non-empty and unique",
            ));
        }
        if !part.width_mm.is_finite()
            || !part.height_mm.is_finite()
            || !part.thickness_mm.is_finite()
            || part.width_mm <= 0.0
            || part.height_mm <= 0.0
            || part.thickness_mm <= 0.0
            || part.thickness_mm > stock.thickness_mm
            || !(part.width_mm * part.height_mm).is_finite()
        {
            return Err(NestingValidationIssue::new(
                "invalid_nesting_part",
                "parts",
                "requested part dimensions must be finite and positive and fit the stock thickness",
            ));
        }
    }

    let margin = stock.edge_margin_mm;
    let usable_area = (stock.width_mm - 2.0 * margin)
        * (stock.height_mm - 2.0 * margin)
        - rectangle_union_area_inside_margin(stock, &no_cut_zones);

    let minimum_part_area = parts
        .iter()
        .map(|part| part.width_mm * part.height_mm)
        .fold(f64::INFINITY, f64::min);

    let area_upper_bound = if parts.is_empty() {
        0
    } else {
        ((usable_area / minimum_part_area) + 1e-9)
            .floor()
            .max(0.0)
            .min(parts.len() as f64) as usize
    };

    let mut ordered_parts = parts;
    ordered_parts.sort_by(|left, right| {
        let left_area = left.width_mm * left.height_mm;
        let right_area = right.width_mm * right.height_mm;
        right_area
            .total_cmp(&left_area)
            .then_with(|| left.id.cmp(&right.id))
    });

    let mut placed: Vec<PlacedNestingPart> = Vec::new();
    let mut unplaced_part_ids = Vec::new();

    for part in ordered_parts {
        let existing_bounds: Vec<NestingRect> =
            placed.iter().map(PlacedNestingPart::bounds).collect();
        let mut selected: Option<PlacedNestingPart> = None;

        for rotation in [NestingRotation::Deg0, NestingRotation::Deg90] {
            let (width, height) = match rotation {
                NestingRotation::Deg0 => (part.width_mm, part.height_mm),
                NestingRotation::Deg90 => (part.height_mm, part.width_mm),
            };

            if width > stock.width_mm - 2.0 * margin
                || height > stock.height_mm - 2.0 * margin
            {
                continue;
            }

            let x_candidates = axis_candidate_coordinates(
                margin,
                stock.width_mm - margin,
                width,
                true,
                stock.kerf_mm,
                &no_cut_zones,
                &existing_bounds,
            );
            let y_candidates = axis_candidate_coordinates(
                margin,
                stock.height_mm - margin,
                height,
                false,
                stock.kerf_mm,
                &no_cut_zones,
                &existing_bounds,
            );

            'positions: for y in &y_candidates {
                for x in &x_candidates {
                    let proposed = PlacedNestingPart {
                        part: part.clone(),
                        x_mm: *x,
                        y_mm: *y,
                        rotation,
                    };
                    let mut trial = placed.clone();
                    trial.push(proposed.clone());

                    if (NestingCandidate {
                        stock,
                        no_cut_zones: no_cut_zones.clone(),
                        placements: trial,
                    })
                    .validate()
                    .is_ok()
                    {
                        selected = Some(proposed);
                        break 'positions;
                    }
                }
            }

            if selected.is_some() {
                break;
            }
        }

        if let Some(placement) = selected {
            placed.push(placement);
        } else {
            unplaced_part_ids.push(part.id);
        }
    }

    placed.sort_by(|left, right| left.part.id.cmp(&right.part.id));
    unplaced_part_ids.sort();

    let upper_bound_attained = placed.len() >= area_upper_bound;
    Ok(NestingSearchReport {
        placed,
        unplaced_part_ids,
        usable_area_mm2: usable_area,
        area_upper_bound,
        upper_bound_attained,
    })
}

fn axis_candidate_coordinates(
    minimum: f64,
    maximum: f64,
    extent: f64,
    horizontal: bool,
    kerf: f64,
    no_cut_zones: &[NestingRect],
    existing: &[NestingRect],
) -> Vec<f64> {
    const EPSILON: f64 = 1e-9;

    let mut candidates = vec![minimum, maximum - extent];

    for zone in no_cut_zones {
        let (start, end) = if horizontal {
            (zone.x_mm, zone.right())
        } else {
            (zone.y_mm, zone.top())
        };
        candidates.push(start - extent);
        candidates.push(end);
    }

    for bounds in existing {
        let (start, end) = if horizontal {
            (bounds.x_mm, bounds.right())
        } else {
            (bounds.y_mm, bounds.top())
        };
        candidates.push(start);
        candidates.push(end + kerf);
        candidates.push(start - extent - kerf);
        candidates.push(end - extent);
    }

    candidates.retain(|coordinate| {
        coordinate.is_finite()
            && *coordinate >= minimum - EPSILON
            && *coordinate + extent <= maximum + EPSILON
    });
    candidates.sort_by(f64::total_cmp);
    candidates.dedup_by(|left, right| (*left - *right).abs() <= EPSILON);
    candidates
}

fn rectangle_union_area_inside_margin(
    stock: NestingStock,
    zones: &[NestingRect],
) -> f64 {
    let margin = stock.edge_margin_mm;
    let min_x = margin;
    let min_y = margin;
    let max_x = stock.width_mm - margin;
    let max_y = stock.height_mm - margin;

    let clipped: Vec<NestingRect> = zones
        .iter()
        .filter_map(|zone| {
            let left = zone.x_mm.max(min_x);
            let bottom = zone.y_mm.max(min_y);
            let right = zone.right().min(max_x);
            let top = zone.top().min(max_y);
            (right > left && top > bottom).then_some(NestingRect {
                x_mm: left,
                y_mm: bottom,
                width_mm: right - left,
                height_mm: top - bottom,
            })
        })
        .collect();

    let mut x_edges: Vec<f64> = clipped
        .iter()
        .flat_map(|zone| [zone.x_mm, zone.right()])
        .collect();
    x_edges.sort_by(f64::total_cmp);
    x_edges.dedup_by(|left, right| (*left - *right).abs() <= 1e-9);

    let mut area = 0.0;
    for interval in x_edges.windows(2) {
        let left = interval[0];
        let right = interval[1];
        if right <= left {
            continue;
        }

        let mut y_intervals: Vec<(f64, f64)> = clipped
            .iter()
            .filter(|zone| zone.x_mm < right && zone.right() > left)
            .map(|zone| (zone.y_mm, zone.top()))
            .collect();
        y_intervals.sort_by(|a, b| {
            a.0.total_cmp(&b.0).then_with(|| a.1.total_cmp(&b.1))
        });

        let mut covered_y = 0.0;
        let mut current: Option<(f64, f64)> = None;
        for (start, end) in y_intervals {
            current = match current {
                None => Some((start, end)),
                Some((current_start, current_end)) if start <= current_end => {
                    Some((current_start, current_end.max(end)))
                }
                Some((current_start, current_end)) => {
                    covered_y += current_end - current_start;
                    Some((start, end))
                }
            };
        }
        if let Some((start, end)) = current {
            covered_y += end - start;
        }

        area += (right - left) * covered_y;
    }

    area
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NestingValidationIssue {
    pub code: &'static str,
    pub path: &'static str,
    pub message: &'static str,
}

impl NestingValidationIssue {
    fn new(code: &'static str, path: &'static str, message: &'static str) -> Self {
        Self { code, path, message }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stock() -> NestingStock {
        NestingStock {
            width_mm: 1200.0,
            height_mm: 600.0,
            thickness_mm: 100.0,
            edge_margin_mm: 10.0,
            kerf_mm: 5.0,
        }
    }

    fn part(id: &str) -> NestingPart {
        NestingPart {
            id: id.to_owned(),
            width_mm: 550.0,
            height_mm: 280.0,
            thickness_mm: 100.0,
        }
    }

    fn four_part_layout() -> Vec<PlacedNestingPart> {
        vec![
            PlacedNestingPart {
                part: part("p1"),
                x_mm: 10.0,
                y_mm: 10.0,
                rotation: NestingRotation::Deg0,
            },
            PlacedNestingPart {
                part: part("p2"),
                x_mm: 565.0,
                y_mm: 10.0,
                rotation: NestingRotation::Deg0,
            },
            PlacedNestingPart {
                part: part("p3"),
                x_mm: 10.0,
                y_mm: 295.0,
                rotation: NestingRotation::Deg0,
            },
            PlacedNestingPart {
                part: part("p4"),
                x_mm: 565.0,
                y_mm: 295.0,
                rotation: NestingRotation::Deg0,
            },
        ]
    }

    #[test]
    fn exact_rns_001_four_part_layout_validates() {
        let candidate = NestingCandidate {
            stock: stock(),
            no_cut_zones: Vec::new(),
            placements: four_part_layout(),
        };
        assert!(candidate.validate().is_ok());
    }

    #[test]
    fn exact_rns_002_layout_respects_full_height_no_cut_stripe() {
        let candidate = NestingCandidate {
            stock: stock(),
            no_cut_zones: vec![NestingRect {
                x_mm: 590.0,
                y_mm: 0.0,
                width_mm: 20.0,
                height_mm: 600.0,
            }],
            placements: vec![
                PlacedNestingPart {
                    part: part("p1"),
                    x_mm: 10.0,
                    y_mm: 10.0,
                    rotation: NestingRotation::Deg0,
                },
                PlacedNestingPart {
                    part: part("p2"),
                    x_mm: 640.0,
                    y_mm: 10.0,
                    rotation: NestingRotation::Deg0,
                },
                PlacedNestingPart {
                    part: part("p3"),
                    x_mm: 10.0,
                    y_mm: 295.0,
                    rotation: NestingRotation::Deg0,
                },
                PlacedNestingPart {
                    part: part("p4"),
                    x_mm: 640.0,
                    y_mm: 295.0,
                    rotation: NestingRotation::Deg0,
                },
            ],
        };

        assert!(candidate.validate().is_ok());
    }

    #[test]
    fn overlapping_parts_are_rejected() {
        let mut placements = four_part_layout();
        placements[1].x_mm = 550.0;
        let candidate = NestingCandidate {
            stock: stock(),
            no_cut_zones: Vec::new(),
            placements,
        };

        let issue = candidate.validate().expect_err("overlap must fail");
        assert_eq!(issue.code, "nesting_parts_overlap_or_kerf_violation");
    }

    #[test]
    fn insufficient_kerf_separation_is_rejected() {
        let mut placements = four_part_layout();
        placements[1].x_mm = 564.0;
        let candidate = NestingCandidate {
            stock: stock(),
            no_cut_zones: Vec::new(),
            placements,
        };

        let issue = candidate.validate().expect_err("kerf shortfall must fail");
        assert_eq!(issue.code, "nesting_parts_overlap_or_kerf_violation");
    }

    #[test]
    fn no_cut_zone_intersection_is_rejected() {
        let candidate = NestingCandidate {
            stock: stock(),
            no_cut_zones: vec![NestingRect {
                x_mm: 550.0,
                y_mm: 0.0,
                width_mm: 20.0,
                height_mm: 600.0,
            }],
            placements: four_part_layout(),
        };

        let issue = candidate.validate().expect_err("no-cut intersection must fail");
        assert_eq!(issue.code, "nesting_part_intersects_no_cut_zone");
    }

    #[test]
    fn perimeter_margin_violation_is_rejected() {
        let mut placements = four_part_layout();
        placements[0].x_mm = 9.0;
        let candidate = NestingCandidate {
            stock: stock(),
            no_cut_zones: Vec::new(),
            placements,
        };

        let issue = candidate.validate().expect_err("margin violation must fail");
        assert_eq!(issue.code, "nesting_part_outside_margin");
    }

    #[test]
    fn part_thicker_than_stock_is_rejected() {
        let mut placements = four_part_layout();
        placements[0].part.thickness_mm = 100.1;
        let candidate = NestingCandidate {
            stock: stock(),
            no_cut_zones: Vec::new(),
            placements,
        };

        let issue = candidate.validate().expect_err("thickness violation must fail");
        assert_eq!(issue.code, "invalid_nesting_part");
    }

    #[test]
    fn duplicate_part_ids_are_rejected() {
        let mut placements = four_part_layout();
        placements[1].part.id = "p1".to_owned();
        let candidate = NestingCandidate {
            stock: stock(),
            no_cut_zones: Vec::new(),
            placements,
        };

        let issue = candidate.validate().expect_err("duplicate ID must fail");
        assert_eq!(issue.code, "invalid_or_duplicate_nesting_part_id");
    }

    #[test]
    fn oversized_part_is_rejected() {
        let mut oversized = part("oversized");
        oversized.width_mm = 1181.0;
        let candidate = NestingCandidate {
            stock: stock(),
            no_cut_zones: Vec::new(),
            placements: vec![PlacedNestingPart {
                part: oversized,
                x_mm: 10.0,
                y_mm: 10.0,
                rotation: NestingRotation::Deg0,
            }],
        };

        let issue = candidate.validate().expect_err("oversized part must fail");
        assert_eq!(issue.code, "nesting_part_outside_margin");
    }

    #[test]
    fn checked_in_synthetic_benchmark_fixture_matches_layout_validator() {
        use serde_json::Value;

        let fixture: Value = serde_json::from_str(include_str!(
            "../../../../docs/research/lithos-form-002/material_nesting_benchmark_v0.1.json"
        ))
        .expect("synthetic nesting fixture must be valid JSON");

        let stock_value = &fixture["stock"];
        let stock = NestingStock {
            width_mm: stock_value["width"].as_f64().expect("stock width"),
            height_mm: stock_value["height"].as_f64().expect("stock height"),
            thickness_mm: stock_value["thickness"].as_f64().expect("stock thickness"),
            edge_margin_mm: stock_value["perimeter_margin"]
                .as_f64()
                .expect("perimeter margin"),
            kerf_mm: stock_value["kerf"].as_f64().expect("kerf"),
        };
        let target = &fixture["target_part"];
        let target_width = target["width"].as_f64().expect("target width");
        let target_height = target["height"].as_f64().expect("target height");
        let target_thickness = target["thickness"]
            .as_str()
            .expect("target thickness mode");
        assert_eq!(target_thickness, "full_stock_thickness");

        for case in fixture["cases"].as_array().expect("case array") {
            let case_id = case["id"].as_str().expect("case ID");
            let mut no_cut_zones = Vec::new();
            for zone in case["no_cut_regions"].as_array().expect("no-cut array") {
                no_cut_zones.push(NestingRect {
                    x_mm: zone["x"].as_f64().expect("zone x"),
                    y_mm: zone["y"].as_f64().expect("zone y"),
                    width_mm: zone["width"].as_f64().expect("zone width"),
                    height_mm: zone["height"].as_f64().expect("zone height"),
                });
            }

            if case_id == "RNS-004" {
                let override_part = &case["target_part_override"];
                let candidate = NestingCandidate {
                    stock,
                    no_cut_zones,
                    placements: vec![PlacedNestingPart {
                        part: NestingPart {
                            id: "oversized".to_owned(),
                            width_mm: override_part["width"]
                                .as_f64()
                                .expect("oversized width"),
                            height_mm: override_part["height"]
                                .as_f64()
                                .expect("oversized height"),
                            thickness_mm: override_part["thickness"]
                                .as_f64()
                                .expect("oversized thickness"),
                        },
                        x_mm: stock.edge_margin_mm,
                        y_mm: stock.edge_margin_mm,
                        rotation: NestingRotation::Deg0,
                    }],
                };
                let issue = candidate
                    .validate()
                    .expect_err("RNS-004 must remain infeasible");
                assert_eq!(issue.code, "nesting_part_outside_margin");
                assert_eq!(
                    case["expected_max_placed_count"].as_u64(),
                    Some(0)
                );
                continue;
            }

            let placements_value = case
                .get("one_feasible_placement_mm")
                .or_else(|| case.get("placement_proof_mm"))
                .expect("feasible case placement proof");
            let mut placements = Vec::new();
            for placement in placements_value.as_array().expect("placement array") {
                let rotation = match placement["rotation_deg"].as_u64() {
                    Some(0) => NestingRotation::Deg0,
                    Some(90) => NestingRotation::Deg90,
                    _ => panic!("unsupported fixture rotation"),
                };
                placements.push(PlacedNestingPart {
                    part: NestingPart {
                        id: placement["part"]
                            .as_str()
                            .expect("part ID")
                            .to_owned(),
                        width_mm: target_width,
                        height_mm: target_height,
                        thickness_mm: stock.thickness_mm,
                    },
                    x_mm: placement["x"].as_f64().expect("placement x"),
                    y_mm: placement["y"].as_f64().expect("placement y"),
                    rotation,
                });
            }

            let candidate = NestingCandidate {
                stock,
                no_cut_zones: no_cut_zones.clone(),
                placements,
            };
            candidate
                .validate()
                .unwrap_or_else(|issue| panic!("{case_id} fixture failed: {}", issue.code));
            assert_eq!(
                candidate.placements.len() as u64,
                case["expected_max_placed_count"]
                    .as_u64()
                    .expect("expected maximum")
            );

            let requested_count = case["requested_parts"]
                .as_u64()
                .expect("requested part count") as usize;
            let requested_parts = if case_id == "RNS-004" {
                let override_part = &case["target_part_override"];
                vec![NestingPart {
                    id: "oversized".to_owned(),
                    width_mm: override_part["width"].as_f64().expect("override width"),
                    height_mm: override_part["height"].as_f64().expect("override height"),
                    thickness_mm: override_part["thickness"]
                        .as_f64()
                        .expect("override thickness"),
                }]
            } else {
                (1..=requested_count)
                    .map(|index| NestingPart {
                        id: format!("p{index}"),
                        width_mm: target_width,
                        height_mm: target_height,
                        thickness_mm: stock.thickness_mm,
                    })
                    .collect()
            };
            let search = bottom_left_search(stock, requested_parts, no_cut_zones)
                .unwrap_or_else(|issue| panic!("{case_id} search failed: {}", issue.code));
            assert_eq!(
                search.placed.len() as u64,
                case["expected_max_placed_count"]
                    .as_u64()
                    .expect("expected maximum")
            );
            if case_id != "RNS-004" {
                assert!(search.upper_bound_attained, "{case_id} did not attain its area bound");
            } else {
                assert!(!search.upper_bound_attained);
            }

            let margin = stock.edge_margin_mm;
            let interior = NestingRect {
                x_mm: margin,
                y_mm: margin,
                width_mm: stock.width_mm - 2.0 * margin,
                height_mm: stock.height_mm - 2.0 * margin,
            };
            let excluded_area: f64 = candidate
                .no_cut_zones
                .iter()
                .map(|zone| {
                    let left = zone.x_mm.max(interior.x_mm);
                    let bottom = zone.y_mm.max(interior.y_mm);
                    let right = zone.right().min(interior.right());
                    let top = zone.top().min(interior.top());
                    (right - left).max(0.0) * (top - bottom).max(0.0)
                })
                .sum();
            let usable_area =
                interior.width_mm * interior.height_mm - excluded_area;
            let target_area = target_width * target_height;
            let area_upper_bound = (usable_area / target_area).floor() as u64;
            assert_eq!(
                area_upper_bound,
                case["expected_max_placed_count"]
                    .as_u64()
                    .expect("expected maximum")
            );
        }
    }

    #[test]
    fn bottom_left_search_reaches_rns_001_area_bound() {
        let report = bottom_left_search(
            stock(),
            (1..=4).map(|index| part(&format!("p{index}"))).collect(),
            Vec::new(),
        )
        .expect("RNS-001 search should be valid");

        assert_eq!(report.placed.len(), 4);
        assert!(report.unplaced_part_ids.is_empty());
        assert_eq!(report.area_upper_bound, 4);
        assert!(report.upper_bound_attained);
    }

    #[test]
    fn bottom_left_search_reaches_rns_002_bound_around_no_cut_stripe() {
        let report = bottom_left_search(
            stock(),
            (1..=4).map(|index| part(&format!("p{index}"))).collect(),
            vec![NestingRect {
                x_mm: 590.0,
                y_mm: 0.0,
                width_mm: 20.0,
                height_mm: 600.0,
            }],
        )
        .expect("RNS-002 search should be valid");

        assert_eq!(report.placed.len(), 4);
        assert_eq!(report.area_upper_bound, 4);
        assert!(report.upper_bound_attained);
    }

    #[test]
    fn bottom_left_search_reports_rns_003_capacity_without_overclaiming() {
        let report = bottom_left_search(
            stock(),
            (1..=5).map(|index| part(&format!("p{index}"))).collect(),
            vec![NestingRect {
                x_mm: 590.0,
                y_mm: 0.0,
                width_mm: 20.0,
                height_mm: 600.0,
            }],
        )
        .expect("RNS-003 search should be valid");

        assert_eq!(report.placed.len(), 4);
        assert_eq!(report.unplaced_part_ids.len(), 1);
        assert_eq!(report.area_upper_bound, 4);
        assert!(report.upper_bound_attained);
    }

    #[test]
    fn bottom_left_search_does_not_claim_optimality_for_an_impossible_shape() {
        let oversized = NestingPart {
            id: "oversized".to_owned(),
            width_mm: 1181.0,
            height_mm: 100.0,
            thickness_mm: 100.0,
        };
        let report = bottom_left_search(stock(), vec![oversized], Vec::new())
            .expect("a valid stock with an impossible requested part is still searchable");

        assert!(report.placed.is_empty());
        assert_eq!(report.unplaced_part_ids, vec!["oversized"]);
        assert!(!report.upper_bound_attained);
    }

    #[test]
    fn overlapping_no_cut_zones_are_not_double_counted_in_area_bound() {
        let zones = vec![
            NestingRect {
                x_mm: 100.0,
                y_mm: 100.0,
                width_mm: 200.0,
                height_mm: 200.0,
            },
            NestingRect {
                x_mm: 200.0,
                y_mm: 150.0,
                width_mm: 200.0,
                height_mm: 200.0,
            },
        ];
        let union = rectangle_union_area_inside_margin(stock(), &zones);

        // 200x200 + 200x200 - 100x150 overlap.
        assert!((union - 65_000.0).abs() < 1e-6);
    }

    #[test]
    fn bottom_left_search_is_stable_under_requested_part_permutation() {
        let forward = vec![part("p1"), part("p2"), part("p3"), part("p4")];
        let reverse = vec![part("p4"), part("p3"), part("p2"), part("p1")];

        let first = bottom_left_search(stock(), forward, Vec::new())
            .expect("forward input should be valid");
        let second = bottom_left_search(stock(), reverse, Vec::new())
            .expect("reverse input should be valid");

        assert_eq!(first.placed, second.placed);
        assert_eq!(first.unplaced_part_ids, second.unplaced_part_ids);
    }

    #[test]
    fn bottom_left_search_uses_rotation_when_only_rotated_part_fits() {
        let narrow_stock = NestingStock {
            width_mm: 400.0,
            height_mm: 600.0,
            thickness_mm: 100.0,
            edge_margin_mm: 10.0,
            kerf_mm: 5.0,
        };
        let unrotated_wide = NestingPart {
            id: "rotated".to_owned(),
            width_mm: 550.0,
            height_mm: 280.0,
            thickness_mm: 100.0,
        };
        let report = bottom_left_search(narrow_stock, vec![unrotated_wide], Vec::new())
            .expect("rotated stock fit search should be valid");

        assert_eq!(report.placed.len(), 1);
        assert_eq!(report.placed[0].rotation, NestingRotation::Deg90);
        assert!(report.upper_bound_attained);
    }

    #[test]
    fn zero_sized_no_cut_zone_is_rejected() {
        let candidate = NestingCandidate {
            stock: stock(),
            no_cut_zones: vec![NestingRect {
                x_mm: 100.0,
                y_mm: 100.0,
                width_mm: 0.0,
                height_mm: 10.0,
            }],
            placements: Vec::new(),
        };

        let issue = candidate.validate().expect_err("zero-size zone must fail");
        assert_eq!(issue.code, "invalid_no_cut_zone");
    }
}
