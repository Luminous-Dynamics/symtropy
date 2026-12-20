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
                no_cut_zones,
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
