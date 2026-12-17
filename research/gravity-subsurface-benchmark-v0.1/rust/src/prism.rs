//! Exact gravity acceleration of one homogeneous axis-aligned rectangular prism.
//!
//! Coordinates are local Cartesian metres: easting, northing, elevation positive up.
//! Prism bounds are west/east, south/north, bottom/top. Density is a contrast in kg/m^3.
//! Returned acceleration is mGal; the vertical component is positive downward.
//! No latitude, terrain, free-air, Bouguer, tide, drift, datum or regional correction is applied.

use std::fmt;

const G: f64 = 6.674_30e-11;
const MS2_TO_MGAL: f64 = 1.0e5;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Prism {
    pub west_m: f64,
    pub east_m: f64,
    pub south_m: f64,
    pub north_m: f64,
    pub bottom_m: f64,
    pub top_m: f64,
    pub density_contrast_kg_m3: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Observation {
    pub easting_m: f64,
    pub northing_m: f64,
    pub elevation_m_up: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GravityVectorMgal {
    pub east_mgal: f64,
    pub north_mgal: f64,
    pub down_mgal: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrismError {
    NonFiniteInput,
    InvalidBounds,
    SingularCornerEvaluation,
    NonFiniteResult,
}

impl fmt::Display for PrismError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFiniteInput => write!(f, "prism and observation inputs must be finite"),
            Self::InvalidBounds => write!(f, "prism bounds must be strictly increasing"),
            Self::SingularCornerEvaluation => write!(f, "singular prism corner or edge evaluation"),
            Self::NonFiniteResult => write!(f, "prism evaluation returned a non-finite value"),
        }
    }
}
impl std::error::Error for PrismError {}

impl Prism {
    pub fn validate(self, obs: Observation) -> Result<(), PrismError> {
        let v = [
            self.west_m,
            self.east_m,
            self.south_m,
            self.north_m,
            self.bottom_m,
            self.top_m,
            self.density_contrast_kg_m3,
            obs.easting_m,
            obs.northing_m,
            obs.elevation_m_up,
        ];
        if v.iter().any(|x| !x.is_finite()) {
            return Err(PrismError::NonFiniteInput);
        }
        if !(self.west_m < self.east_m && self.south_m < self.north_m && self.bottom_m < self.top_m)
        {
            return Err(PrismError::InvalidBounds);
        }
        Ok(())
    }
}

// Stable ln(sqrt(a^2+b^2+c^2)+b). For b<0 use the conjugate identity.
fn log_r_plus(a: f64, b: f64, c: f64) -> Result<f64, PrismError> {
    let q = a.hypot(c);
    let r = q.hypot(b);
    if !q.is_finite() || !r.is_finite() {
        return Err(PrismError::NonFiniteResult);
    }
    if q == 0.0 {
        if b > 0.0 {
            return Ok((2.0 * b).ln());
        }
        return Err(PrismError::SingularCornerEvaluation);
    }
    let x = if b >= 0.0 {
        (r + b).ln()
    } else {
        2.0 * q.ln() - (r - b).ln()
    };
    if x.is_finite() {
        Ok(x)
    } else {
        Err(PrismError::NonFiniteResult)
    }
}

fn corner(x: f64, y: f64, z: f64) -> Result<[f64; 3], PrismError> {
    let r = x.hypot(y).hypot(z);
    if !r.is_finite() || r == 0.0 {
        return Err(PrismError::SingularCornerEvaluation);
    }

    let mut east = 0.0;
    if y != 0.0 {
        east += y * log_r_plus(x, z, y)?;
    }
    if z != 0.0 {
        east += z * log_r_plus(x, y, z)?;
    }
    if x != 0.0 {
        east -= x * ((y / r) * (z / x)).atan();
    }

    let mut north = 0.0;
    if z != 0.0 {
        north += z * log_r_plus(y, x, z)?;
    }
    if x != 0.0 {
        north += x * log_r_plus(y, z, x)?;
    }
    if y != 0.0 {
        north -= y * ((x / r) * (z / y)).atan();
    }

    let mut up = 0.0;
    if x != 0.0 {
        up += x * log_r_plus(x, y, z)?;
    }
    if y != 0.0 {
        up += y * log_r_plus(y, x, z)?;
    }
    if z != 0.0 {
        up -= z * ((x / r) * (y / z)).atan();
    }

    if [east, north, up].iter().all(|v| v.is_finite()) {
        Ok([east, north, up])
    } else {
        Err(PrismError::NonFiniteResult)
    }
}

/// Exact Newtonian acceleration of one homogeneous rectangular prism.
pub fn prism_gravity_mgal(prism: Prism, obs: Observation) -> Result<GravityVectorMgal, PrismError> {
    prism.validate(obs)?;
    if prism.density_contrast_kg_m3 == 0.0 {
        return Ok(GravityVectorMgal {
            east_mgal: 0.0,
            north_mgal: 0.0,
            down_mgal: 0.0,
        });
    }

    let xs = [prism.west_m - obs.easting_m, prism.east_m - obs.easting_m];
    let ys = [
        prism.south_m - obs.northing_m,
        prism.north_m - obs.northing_m,
    ];
    let zs = [
        prism.bottom_m - obs.elevation_m_up,
        prism.top_m - obs.elevation_m_up,
    ];
    let mut sum = [0.0_f64; 3];

    for (i, x) in xs.iter().enumerate() {
        for (j, y) in ys.iter().enumerate() {
            for (k, z) in zs.iter().enumerate() {
                let sign = if (i + j + k) % 2 == 0 { 1.0 } else { -1.0 };
                let f = corner(*x, *y, *z)?;
                for (total, term) in sum.iter_mut().zip(f) {
                    *total += sign * term;
                }
            }
        }
    }

    let scale = G * prism.density_contrast_kg_m3 * MS2_TO_MGAL;
    let result = GravityVectorMgal {
        east_mgal: scale * sum[0],
        north_mgal: scale * sum[1],
        down_mgal: -scale * sum[2],
    };
    if [result.east_mgal, result.north_mgal, result.down_mgal]
        .iter()
        .all(|v| v.is_finite())
    {
        Ok(result)
    } else {
        Err(PrismError::NonFiniteResult)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p() -> Prism {
        Prism {
            west_m: -100.0,
            east_m: 100.0,
            south_m: -150.0,
            north_m: 150.0,
            bottom_m: -1000.0,
            top_m: -100.0,
            density_contrast_kg_m3: 2670.0,
        }
    }
    fn o(e: f64, n: f64, u: f64) -> Observation {
        Observation {
            easting_m: e,
            northing_m: n,
            elevation_m_up: u,
        }
    }
    fn close(a: f64, b: f64, t: f64) {
        assert!((a - b).abs() <= t, "{a:.12e} != {b:.12e}");
    }

    #[test]
    fn centre_reference() {
        let g = prism_gravity_mgal(p(), o(0.0, 0.0, 0.0)).unwrap();
        close(g.east_mgal, 0.0, 1e-12);
        close(g.north_mgal, 0.0, 1e-12);
        close(g.down_mgal, 6.699_061_67, 2e-8);
    }
    #[test]
    fn off_axis_reference() {
        let g = prism_gravity_mgal(p(), o(50.0, 40.0, 0.0)).unwrap();
        close(g.east_mgal, -1.156_451_71, 2e-8);
        close(g.north_mgal, -0.723_969_41, 2e-8);
        close(g.down_mgal, 6.265_198_19, 2e-8);
    }
    #[test]
    fn reflection_and_density_linearity() {
        let a = prism_gravity_mgal(p(), o(50.0, 40.0, 0.0)).unwrap();
        let b = prism_gravity_mgal(p(), o(-50.0, 40.0, 0.0)).unwrap();
        close(a.east_mgal, -b.east_mgal, 1e-12);
        close(a.north_mgal, b.north_mgal, 1e-12);
        close(a.down_mgal, b.down_mgal, 1e-12);
        let twice = Prism {
            density_contrast_kg_m3: 5340.0,
            ..p()
        };
        let c = prism_gravity_mgal(twice, o(50.0, 40.0, 0.0)).unwrap();
        close(c.down_mgal, 2.0 * a.down_mgal, 1e-12);
    }
    #[test]
    fn zero_density_is_zero() {
        let zero = Prism {
            density_contrast_kg_m3: 0.0,
            ..p()
        };
        assert_eq!(
            prism_gravity_mgal(zero, o(0.0, 0.0, 0.0)).unwrap(),
            GravityVectorMgal {
                east_mgal: 0.0,
                north_mgal: 0.0,
                down_mgal: 0.0
            }
        );
    }
    #[test]
    fn rejects_invalid_and_nonfinite_inputs() {
        let bad = Prism {
            east_m: -101.0,
            ..p()
        };
        assert_eq!(
            prism_gravity_mgal(bad, o(0.0, 0.0, 0.0)),
            Err(PrismError::InvalidBounds)
        );
        assert_eq!(
            prism_gravity_mgal(p(), o(f64::NAN, 0.0, 0.0)),
            Err(PrismError::NonFiniteInput)
        );
    }
    #[test]
    fn rejects_exact_vertex() {
        assert_eq!(
            prism_gravity_mgal(p(), o(-100.0, -150.0, -1000.0)),
            Err(PrismError::SingularCornerEvaluation)
        );
    }
}
