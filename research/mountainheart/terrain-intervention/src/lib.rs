//! Deterministic analytical reference for terrain cut/fill accounting.
//!
//! The input terrain is a regular grid of elevations. Each grid cell is split
//! along the fixed p00-p11 diagonal into two planar triangles. The design
//! surface is a plane. Cut and fill are integrated exactly for this piecewise
//! linear model by clipping each triangle at zero signed depth.
//!
//! Positive (terrain - design) depth is cut; negative depth is fill.
//! This is a reference model, not a geotechnical or construction estimator.

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum TerrainError {
    TooFewNodes { nx: usize, ny: usize },
    DimensionOverflow,
    ElevationCount { expected: usize, actual: usize },
    InvalidSpacing { dx: f64, dy: f64 },
    NonFiniteElevation { index: usize },
    NonFiniteDesignPlane,
    NonFiniteDerivedValue { stage: &'static str },
}

impl fmt::Display for TerrainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooFewNodes { nx, ny } => {
                write!(f, "grid requires at least 2x2 nodes; got {nx}x{ny}")
            }
            Self::DimensionOverflow => write!(f, "grid dimensions overflow addressable memory"),
            Self::ElevationCount { expected, actual } => {
                write!(f, "expected {expected} elevations, got {actual}")
            }
            Self::InvalidSpacing { dx, dy } => {
                write!(f, "grid spacing must be finite and positive; got dx={dx}, dy={dy}")
            }
            Self::NonFiniteElevation { index } => {
                write!(f, "elevation at flat index {index} is not finite")
            }
            Self::NonFiniteDesignPlane => write!(f, "design plane coefficients must be finite"),
            Self::NonFiniteDerivedValue { stage } => {
                write!(f, "non-finite derived value during {stage}")
            }
        }
    }
}

impl std::error::Error for TerrainError {}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DesignPlane {
    /// Elevation = a*x + b*y + c, with x/y in metres and elevation in metres.
    pub a: f64,
    pub b: f64,
    pub c: f64,
}

impl DesignPlane {
    pub const fn horizontal(elevation_m: f64) -> Self {
        Self { a: 0.0, b: 0.0, c: elevation_m }
    }

    fn elevation_at(self, x: f64, y: f64) -> f64 {
        self.a.mul_add(x, self.b.mul_add(y, self.c))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TerrainGrid {
    pub nx: usize,
    pub ny: usize,
    pub dx_m: f64,
    pub dy_m: f64,
    /// Row-major node elevations: index = row * nx + column.
    pub elevations_m: Vec<f64>,
}

impl TerrainGrid {
    pub fn validate(&self, design: DesignPlane) -> Result<(), TerrainError> {
        if self.nx < 2 || self.ny < 2 {
            return Err(TerrainError::TooFewNodes { nx: self.nx, ny: self.ny });
        }
        let expected = self.nx.checked_mul(self.ny).ok_or(TerrainError::DimensionOverflow)?;
        if self.elevations_m.len() != expected {
            return Err(TerrainError::ElevationCount { expected, actual: self.elevations_m.len() });
        }
        if !self.dx_m.is_finite()
            || !self.dy_m.is_finite()
            || self.dx_m <= 0.0
            || self.dy_m <= 0.0
        {
            return Err(TerrainError::InvalidSpacing { dx: self.dx_m, dy: self.dy_m });
        }
        if !design.a.is_finite() || !design.b.is_finite() || !design.c.is_finite() {
            return Err(TerrainError::NonFiniteDesignPlane);
        }
        let x_extent = (self.nx - 1) as f64 * self.dx_m;
        let y_extent = (self.ny - 1) as f64 * self.dy_m;
        let area = x_extent * y_extent;
        if !x_extent.is_finite() || !y_extent.is_finite() || !area.is_finite() || area <= 0.0 {
            return Err(TerrainError::NonFiniteDerivedValue {
                stage: "grid extent/area validation",
            });
        }
        for (index, z) in self.elevations_m.iter().enumerate() {
            if !z.is_finite() {
                return Err(TerrainError::NonFiniteElevation { index });
            }
        }
        for row in 0..self.ny {
            for col in 0..self.nx {
                let x = col as f64 * self.dx_m;
                let y = row as f64 * self.dy_m;
                let z = self.elevations_m[row * self.nx + col];
                let depth = z - design.elevation_at(x, y);
                if !x.is_finite() || !y.is_finite() || !depth.is_finite() {
                    return Err(TerrainError::NonFiniteDerivedValue {
                        stage: "node coordinate/design depth validation",
                    });
                }
            }
        }
        Ok(())
    }

    #[inline]
    fn node(&self, row: usize, col: usize) -> (f64, f64, f64) {
        let x = col as f64 * self.dx_m;
        let y = row as f64 * self.dy_m;
        let terrain_z = self.elevations_m[row * self.nx + col];
        (x, y, terrain_z)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EarthworkMetrics {
    pub analyzed_area_m2: f64,
    pub cut_volume_m3: f64,
    pub fill_volume_m3: f64,
    pub total_earthwork_m3: f64,
    /// Positive means net excavation; negative means net imported fill.
    pub net_cut_minus_fill_m3: f64,
    /// Independent signed integral of (terrain - design) over the mesh.
    pub signed_reference_volume_m3: f64,
    /// Absolute difference between signed integral and cut-minus-fill.
    pub conservation_residual_m3: f64,
    /// Mean absolute vertical separation over the analyzed area.
    pub mean_absolute_separation_m: f64,
}

#[derive(Debug, Clone, Copy)]
struct Vertex {
    x: f64,
    y: f64,
    d: f64,
}

/// Clip a triangle against d >= 0 or d <= 0 and integrate |d| over it.
/// The clipped polygon remains convex; fan triangulation integrates a linear
/// field exactly on each triangle.
fn integrate_signed_side(triangle: [Vertex; 3], keep_positive: bool) -> f64 {
    let inside = |d: f64| if keep_positive { d >= 0.0 } else { d <= 0.0 };
    let mut polygon = Vec::with_capacity(4);
    let mut previous = triangle[2];
    let mut previous_inside = inside(previous.d);

    for current in triangle {
        let current_inside = inside(current.d);
        if current_inside {
            if !previous_inside {
                polygon.push(previous.interpolate_to_zero(current));
            }
            polygon.push(current);
        } else if previous_inside {
            polygon.push(previous.interpolate_to_zero(current));
        }
        previous = current;
        previous_inside = current_inside;
    }

    if polygon.len() < 3 {
        return 0.0;
    }

    let origin = polygon[0];
    let mut volume = 0.0;
    for i in 1..(polygon.len() - 1) {
        let p = polygon[i];
        let q = polygon[i + 1];
        let twice_area = ((p.x - origin.x) * (q.y - origin.y)
            - (p.y - origin.y) * (q.x - origin.x)).abs();
        let area = 0.5 * twice_area;
        let d0 = if keep_positive { origin.d } else { -origin.d };
        let d1 = if keep_positive { p.d } else { -p.d };
        let d2 = if keep_positive { q.d } else { -q.d };
        volume += area * (d0 + d1 + d2) / 3.0;
    }
    volume
}

impl Vertex {
    fn interpolate_to_zero(self, other: Self) -> Self {
        let t = self.d / (self.d - other.d);
        Self {
            x: self.x + t * (other.x - self.x),
            y: self.y + t * (other.y - self.y),
            d: 0.0,
        }
    }
}

fn integrate_triangle(triangle: [Vertex; 3]) -> (f64, f64, f64) {
    let twice_area = ((triangle[1].x - triangle[0].x) * (triangle[2].y - triangle[0].y)
        - (triangle[1].y - triangle[0].y) * (triangle[2].x - triangle[0].x)).abs();
    let area = 0.5 * twice_area;
    let signed = area * (triangle[0].d + triangle[1].d + triangle[2].d) / 3.0;
    let cut = integrate_signed_side(triangle, true);
    let fill = integrate_signed_side(triangle, false);
    (cut, fill, signed)
}

/// Analyze cut/fill for a regular elevation grid and a planar design surface.
///
/// The fixed cell diagonal makes the piecewise-planar terrain definition
/// explicit and reproducible. Results are exact for that triangulated model,
/// not for unknown terrain between survey points.
pub fn analyze(grid: &TerrainGrid, design: DesignPlane) -> Result<EarthworkMetrics, TerrainError> {
    grid.validate(design)?;

    let mut cut = 0.0;
    let mut fill = 0.0;
    let mut signed = 0.0;

    for row in 0..(grid.ny - 1) {
        for col in 0..(grid.nx - 1) {
            let p00 = grid.node(row, col);
            let p10 = grid.node(row, col + 1);
            let p01 = grid.node(row + 1, col);
            let p11 = grid.node(row + 1, col + 1);

            let vertex = |p: (f64, f64, f64)| Vertex {
                x: p.0,
                y: p.1,
                d: p.2 - design.elevation_at(p.0, p.1),
            };

            let triangles = [
                [vertex(p00), vertex(p10), vertex(p11)],
                [vertex(p00), vertex(p11), vertex(p01)],
            ];
            for triangle in triangles {
                let (triangle_cut, triangle_fill, triangle_signed) = integrate_triangle(triangle);
                cut += triangle_cut;
                fill += triangle_fill;
                signed += triangle_signed;
                if !cut.is_finite() || !fill.is_finite() || !signed.is_finite() {
                    return Err(TerrainError::NonFiniteDerivedValue {
                        stage: "earthwork integration",
                    });
                }
            }
        }
    }

    let analyzed_area = (grid.nx - 1) as f64 * grid.dx_m
        * (grid.ny - 1) as f64 * grid.dy_m;
    let net = cut - fill;
    let total = cut + fill;
    Ok(EarthworkMetrics {
        analyzed_area_m2: analyzed_area,
        cut_volume_m3: cut,
        fill_volume_m3: fill,
        total_earthwork_m3: total,
        net_cut_minus_fill_m3: net,
        signed_reference_volume_m3: signed,
        conservation_residual_m3: (signed - net).abs(),
        mean_absolute_separation_m: total / analyzed_area,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(nx: usize, ny: usize, dx: f64, dy: f64, elevations_m: Vec<f64>) -> TerrainGrid {
        TerrainGrid { nx, ny, dx_m: dx, dy_m: dy, elevations_m }
    }

    fn close(actual: f64, expected: f64) {
        let tolerance = 1.0e-10_f64.max(expected.abs() * 1.0e-10);
        assert!(
            (actual - expected).abs() <= tolerance,
            "actual={actual:.15}, expected={expected:.15}"
        );
    }

    #[test]
    fn flat_surface_has_zero_intervention() {
        let result = analyze(
            &grid(2, 2, 3.0, 4.0, vec![10.0; 4]),
            DesignPlane::horizontal(10.0),
        )
        .unwrap();
        close(result.analyzed_area_m2, 12.0);
        close(result.cut_volume_m3, 0.0);
        close(result.fill_volume_m3, 0.0);
        close(result.conservation_residual_m3, 0.0);
    }

    #[test]
    fn constant_raise_is_exact_fill() {
        let result = analyze(
            &grid(2, 2, 1.0, 1.0, vec![0.0; 4]),
            DesignPlane::horizontal(2.0),
        )
        .unwrap();
        close(result.cut_volume_m3, 0.0);
        close(result.fill_volume_m3, 2.0);
        close(result.mean_absolute_separation_m, 2.0);
    }

    #[test]
    fn constant_lower_is_exact_cut() {
        let result = analyze(
            &grid(2, 2, 2.0, 3.0, vec![5.0; 4]),
            DesignPlane::horizontal(2.0),
        )
        .unwrap();
        close(result.analyzed_area_m2, 6.0);
        close(result.cut_volume_m3, 18.0);
        close(result.fill_volume_m3, 0.0);
    }

    #[test]
    fn matching_sloping_plane_has_zero_intervention() {
        let elevations = vec![0.0, 2.0, 4.0, 6.0];
        let result = analyze(
            &grid(2, 2, 2.0, 3.0, elevations),
            DesignPlane {
                a: 1.0,
                b: 2.0,
                c: 0.0,
            },
        )
        .unwrap();
        close(result.total_earthwork_m3, 0.0);
    }

    #[test]
    fn mixed_sign_triangle_clipping_matches_analytic_integral() {
        // Both mesh triangles have depths [1, -1, -1]. Each contributes
        // cut=1/24 and net=-1/6; the square therefore has cut=1/12,
        // fill=5/12, and signed volume=-1/3.
        let result = analyze(
            &grid(2, 2, 1.0, 1.0, vec![1.0, -1.0, -1.0, -1.0]),
            DesignPlane::horizontal(0.0),
        )
        .unwrap();
        close(result.cut_volume_m3, 1.0 / 12.0);
        close(result.fill_volume_m3, 5.0 / 12.0);
        close(result.signed_reference_volume_m3, -1.0 / 3.0);
        close(result.conservation_residual_m3, 0.0);
    }

    #[test]
    fn vertical_datum_translation_preserves_volumes() {
        let base_grid = grid(2, 2, 2.0, 3.0, vec![3.0, 4.0, 5.0, 6.0]);
        let base_design = DesignPlane { a: 0.5, b: 0.25, c: 1.0 };
        let base = analyze(&base_grid, base_design).unwrap();

        let shifted_grid = grid(2, 2, 2.0, 3.0, vec![1003.0, 1004.0, 1005.0, 1006.0]);
        let shifted_design = DesignPlane { a: 0.5, b: 0.25, c: 1001.0 };
        let shifted = analyze(&shifted_grid, shifted_design).unwrap();

        close(shifted.cut_volume_m3, base.cut_volume_m3);
        close(shifted.fill_volume_m3, base.fill_volume_m3);
    }

    #[test]
    fn planar_surface_integral_is_invariant_to_grid_refinement() {
        // The same affine terrain and horizontal design are represented by
        // one coarse cell and four refined cells over the same 2m x 3m area.
        let coarse = grid(2, 2, 2.0, 3.0, vec![5.0, 7.0, 11.0, 13.0]);
        let fine = grid(
            3,
            3,
            1.0,
            1.5,
            vec![5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0],
        );
        let design = DesignPlane::horizontal(4.0);
        let coarse_result = analyze(&coarse, design).unwrap();
        let fine_result = analyze(&fine, design).unwrap();

        close(coarse_result.cut_volume_m3, 30.0);
        close(fine_result.cut_volume_m3, coarse_result.cut_volume_m3);
        close(fine_result.fill_volume_m3, 0.0);
    }

    #[test]
    fn rejects_non_finite_elevation() {
        let error = analyze(
            &grid(2, 2, 1.0, 1.0, vec![0.0, f64::NAN, 0.0, 0.0]),
            DesignPlane::horizontal(0.0),
        )
        .unwrap_err();
        assert_eq!(error, TerrainError::NonFiniteElevation { index: 1 });
    }

    #[test]
    fn rejects_invalid_spacing_and_dimensions() {
        assert!(matches!(
            analyze(&grid(2, 2, 0.0, 1.0, vec![0.0; 4]), DesignPlane::horizontal(0.0)),
            Err(TerrainError::InvalidSpacing { .. })
        ));
        assert!(matches!(
            analyze(&grid(1, 2, 1.0, 1.0, vec![0.0; 2]), DesignPlane::horizontal(0.0)),
            Err(TerrainError::TooFewNodes { .. })
        ));
    }

    #[test]
    fn rejects_elevation_count_mismatch() {
        let error = analyze(
            &grid(2, 2, 1.0, 1.0, vec![0.0; 3]),
            DesignPlane::horizontal(0.0),
        )
        .unwrap_err();
        assert_eq!(error, TerrainError::ElevationCount { expected: 4, actual: 3 });
    }

    #[test]
    fn rejects_dimension_overflow() {
        let grid = TerrainGrid {
            nx: usize::MAX,
            ny: 2,
            dx_m: 1.0,
            dy_m: 1.0,
            elevations_m: Vec::new(),
        };
        assert_eq!(
            analyze(&grid, DesignPlane::horizontal(0.0)).unwrap_err(),
            TerrainError::DimensionOverflow
        );
    }

    #[test]
    fn rejects_derived_extent_overflow() {
        let grid = TerrainGrid {
            nx: 2,
            ny: 2,
            dx_m: f64::MAX,
            dy_m: f64::MAX,
            elevations_m: vec![0.0; 4],
        };
        assert!(matches!(
            analyze(&grid, DesignPlane::horizontal(0.0)),
            Err(TerrainError::NonFiniteDerivedValue { .. })
        ));
    }

    #[test]
    fn rejects_non_finite_design_plane() {
        assert_eq!(
            analyze(
                &grid(2, 2, 1.0, 1.0, vec![0.0; 4]),
                DesignPlane {
                    a: f64::INFINITY,
                    b: 0.0,
                    c: 0.0,
                },
            )
            .unwrap_err(),
            TerrainError::NonFiniteDesignPlane
        );
    }
}
